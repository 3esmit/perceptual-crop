#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

pub use perceptual_core::Rgb;

mod algorithm;

/// ImageHash 4.3.2 fingerprint of RGB8 input with 1 to 1024 pixels on each axis.
pub fn hash(image: &Rgb<'_>) -> Result<Vec<String>, &'static str> {
    image.validate()?;
    algorithm::hash(image)
}

/// ImageHash 5.0.3 fingerprint for new indexes. See [`hash`] for 4.3.2.
pub fn hash_imagehash5(image: &Rgb<'_>) -> Result<Vec<String>, &'static str> {
    image.validate()?;
    algorithm::imagehash5(image)
}

#[test]
fn versioned_fingerprints() {
    let image = Rgb {
        width: 2,
        height: 1,
        pixels: &[255, 255, 255, 129, 129, 129],
    };
    assert_eq!(hash(&image).unwrap(), ["0000000000000000"; 2]);
    assert_eq!(hash_imagehash5(&image).unwrap(), ["0000000000000000"]);
    assert!(hash_imagehash5(&Rgb {
        pixels: &[],
        ..image
    })
    .is_err());
}

#[test]
fn rejects_incomplete_rgb_data() {
    let frame = Rgb {
        width: 1,
        height: 1,
        pixels: &[0, 1],
    };
    assert!(hash(&frame).is_err());
}
