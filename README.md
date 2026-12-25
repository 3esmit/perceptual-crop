# perceptual-crop

Crop-resistant image hashing in Rust using connected regions and horizontal dHash.

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/perceptual-crop.git perceptual-crop
```

```rust
use perceptual_crop::Rgb;

let rgb = vec![127; 64 * 64 * 3];
let image = Rgb { width: 64, height: 64, pixels: &rgb };
let signature = perceptual_crop::hash(&image).unwrap();
```

Pass one decoded `Rgb` image with each dimension between 1 and 1024 pixels. Supply exactly `width * height * 3` bytes of packed RGB8 in row-major order, with orientation already applied.

The `Vec<String>` holds one 64-bit hexadecimal dHash per region. Preserve order and duplicates. Match regions by Hamming distance and consider both match count and distance.

The algorithm finds connected regions larger than 500 pixels in a smoothed 300×300 thumbnail. It hashes the corresponding boxes in the input image and falls back to the full image when no region qualifies.

## Development

Run `cargo test --all-features` with Rust 1.90 or later. This library can be built and used independently of PhotoPrism.

## References

- <https://github.com/JohannesBuchner/imagehash>
- <https://github.com/python-pillow/Pillow/blob/13.0.0/src/libImaging/Resample.c>

## Origin and license

Extracted from the Rust similarity implementation in `3esmit/photoprism` at `cf2593cf24a7f5633393ce2afda87690086749eb`. See [AGPL-3.0-or-later](LICENSE).
