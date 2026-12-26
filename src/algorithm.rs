//! ImageHash crop-resistant hash. Segment a smoothed 300×300 thumbnail,
//! then compute horizontal dHash on each bounding box in the original RGB
//! image. The order and multiplicity of the hashes matter for comparison.

use crate::Rgb;
use perceptual_core::pixels::gray_lanczos;
use perceptual_dhash as dhash;

const SIDE: usize = 300;
const STRIDE: usize = SIDE + 2;
const VISITED: u8 = 2;

// Pillow approximates GaussianBlur(2) with three extended box passes on
// each axis. At box radius 1.375, the center three samples have weight
// 1/3.75 and the two end samples split the remaining weight. Round to
// bytes after each pass using Pillow's 24-bit fixed-point coefficients.
fn blur(gray: &mut [u8]) {
    const UNIT: u32 = 1 << 24;
    const CENTER: u32 = UNIT * 4 / 15;
    const END: u32 = (UNIT - 3 * CENTER) / 2;
    let mut tmp = vec![0; gray.len()];
    for step in [1, SIDE] {
        for _ in 0..3 {
            for (i, pixel) in tmp.iter_mut().enumerate() {
                let x = (i / step) % SIDE;
                let at = |j: usize| u32::from(gray[i - x * step + j * step]);
                let inner = at(x.saturating_sub(1)) + at(x) + at((x + 1).min(SIDE - 1));
                let outer = at(x.saturating_sub(2)) + at((x + 2).min(SIDE - 1));
                *pixel = ((inner * CENTER + outer * END + UNIT / 2) >> 24) as u8;
            }
            gray.copy_from_slice(&tmp);
        }
    }
}

fn mask(gray: &[u8]) -> Vec<u8> {
    // A 3×3 median exceeds 128 exactly when five or more samples do.
    // Replicate edges during filtering and pad the result for flood fill.
    let mut result = vec![VISITED; STRIDE * STRIDE];
    for y in 0..SIDE {
        for x in 0..SIDE {
            let mut count = 0;
            for row in [y.saturating_sub(1), y, (y + 1).min(SIDE - 1)] {
                for col in [x.saturating_sub(1), x, (x + 1).min(SIDE - 1)] {
                    count += u8::from(gray[row * SIDE + col] > 128);
                }
            }
            result[(y + 1) * STRIDE + x + 1] = u8::from(count >= 5);
        }
    }
    result
}

fn segments(mut mask: Vec<u8>) -> Vec<[usize; 4]> {
    let mut boxes = Vec::new();
    let mut pending = Vec::new();
    // ImageHash counts its four sentinel borders in the stopping condition
    // for dark regions. A one-pixel component never revisits its seed, so
    // those isolated pixels are absent from that count.
    let mut assigned = 4 * SIDE;
    for target in [1, 0] {
        for seed in 0..mask.len() {
            if target == 0 && assigned >= SIDE * SIDE {
                break;
            }
            if mask[seed] != target {
                continue;
            }
            mask[seed] = VISITED;
            pending.push(seed);
            let (mut left, mut top, mut right, mut bottom) = (SIDE, SIDE, 0, 0);
            let mut area = 0;
            while let Some(i) = pending.pop() {
                let x = i % STRIDE - 1;
                let y = i / STRIDE - 1;
                left = left.min(x);
                top = top.min(y);
                right = right.max(x + 1);
                bottom = bottom.max(y + 1);
                area += 1;
                for j in [i - 1, i + 1, i - STRIDE, i + STRIDE] {
                    if mask[j] == target {
                        mask[j] = VISITED;
                        pending.push(j);
                    }
                }
            }
            if area > 1 {
                assigned += area;
            }
            if area > 500 {
                boxes.push([left, top, right, bottom]);
            }
        }
    }
    if boxes.is_empty() {
        boxes.push([0, 0, SIDE, SIDE]);
    }
    boxes
}

pub fn hash(image: &Rgb<'_>) -> Result<Vec<String>, &'static str> {
    hash_regions(image, false)
}

pub(crate) fn imagehash5(image: &Rgb<'_>) -> Result<Vec<String>, &'static str> {
    hash_regions(image, true)
}

fn hash_regions(image: &Rgb<'_>, skip_empty: bool) -> Result<Vec<String>, &'static str> {
    let mut gray = gray_lanczos(image, SIDE, SIDE);
    blur(&mut gray);
    let mut hashes = Vec::new();
    let mut pixels = Vec::new();
    let scale =
        |n: usize, size: usize| (n as f64 * (size as f64 / SIDE as f64)).round_ties_even() as usize;
    for [left, top, right, bottom] in segments(mask(&gray)) {
        let (x0, x1) = (scale(left, image.width), scale(right, image.width));
        let (y0, y1) = (scale(top, image.height), scale(bottom, image.height));
        if x0 == x1 || y0 == y1 {
            // 4.3.2 hashes an empty box as black. 5.0.3 skips only
            // empty boxes, preserving zero hashes from nonempty ones.
            if !skip_empty {
                hashes.push("0000000000000000".to_owned());
            }
        } else if x1 - x0 == image.width && y1 - y0 == image.height {
            hashes.extend(dhash::hash(image)?);
        } else {
            pixels.clear();
            for y in y0..y1 {
                let offset = y * image.width;
                pixels.extend_from_slice(&image.pixels[(offset + x0) * 3..(offset + x1) * 3]);
            }
            hashes.extend(dhash::hash(&Rgb {
                width: x1 - x0,
                height: y1 - y0,
                pixels: &pixels,
            })?);
        }
    }
    if hashes.is_empty() {
        return dhash::hash(image);
    }
    Ok(hashes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_imagehash_on_diagonal_ramps() {
        let mut pixels = Vec::new();
        for y in 0..97 {
            for x in 0..152 {
                pixels.extend_from_slice(&[(x * 3 + y * 5) as u8; 3]);
            }
        }
        let image = Rgb {
            width: 152,
            height: 97,
            pixels: &pixels,
        };
        assert_eq!(
            hash(&image).unwrap(),
            [
                "fefcf9e3c79f3f7f",
                "e7ce9c73e7ce9c39",
                "e7cf9f3e7cf9f3e7",
                "ffffffffffffffff",
                "f3e7cf9e39f3e7cf",
                "9e3c79f3cf9e3c7b",
                "fefcf9e3c79f3f7f",
            ]
        );
    }

    #[test]
    fn skips_final_dark_region_within_border_allowance() {
        let mut gray = vec![255; SIDE * SIDE];
        gray[..3 * SIDE].fill(0);
        assert_eq!(segments(mask(&gray)), [[0, 3, SIDE, SIDE]]);
    }
}
