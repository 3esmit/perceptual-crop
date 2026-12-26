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

Use `hash` for ImageHash 4.3.2. For ImageHash 5.0.3 use `hash_imagehash5`, which skips boxes that round to zero area and falls back to the full image when none remain. The 4.3.2 API retains a zero dHash for each empty box.

## Implementation notes

A 3×3 median exceeds 128 exactly when at least five samples do, so Rust counts those samples directly. Flood fill tracks each region’s area and bounding box in a padded mask, and successive crops share a reusable pixel buffer. For a 2×1 image with gray levels 255 and 129, `hash` returns two zero hashes and `hash_imagehash5` returns one. The latter skips the empty box and keeps the zero hash of the nonempty region.

### Lossless index storage

An index can store each 16-digit hexadecimal value as 8 bytes, halving the payload. Keep the original byte order and restore leading zeros when formatting the string. Preserve the sequence order and all associated metadata. Round-trip checks recovered every tested value. This is an optional storage format. The public API and hashing cost are unchanged.

## Performance and resource use

The v7 run checked all 10 cases below against freshly executed references and the v6 outputs. The v6 column gives the earlier Rust median for the same input. The two runs were independent, so changes between releases also reflect machine load.

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process ran on one logical CPU. Different cases could run concurrently. Times are per call. Noise uses NumPy 2.3.5 with a fresh default_rng(51979) for each RGB size. The pattern combines gradients, XOR and products of pixel coordinates. Rust returns hexadecimal strings. The reference timing excludes conversion to hexadecimal.

CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations. Rust used one thread.

### `hash` and ImageHash 4.3.2

All 5 outputs matched. Rust had a lower median in 5 of 5 cases. Each row uses 51 warm Rust calls and 11 reference calls. A ratio above 1 favors Rust.

| Input | v6 µs | v7 µs | v7 p95 µs | Ref µs | Ref p95 µs | Ref / Rust | Calls/s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 5697.2 | 5731.2 | 9426.2 | 374,459 | 529,154 | 65.337× | 174.5 |
| 512×512 noise | 8729.1 | 10,482 | 15,451 | 522,523 | 813,956 | 49.850× | 95.40 |
| 512×512 pattern | 9417.9 | 10,563 | 21,200 | 579,881 | 643,316 | 54.895× | 94.67 |
| 640×480 noise | 9305.5 | 11,167 | 24,075 | 475,271 | 779,454 | 42.561× | 89.55 |
| 1024×1024 noise | 13,953 | 16,544 | 28,393 | 606,453 | 995,515 | 36.656× | 60.44 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 5646.9 | 400,204 | 2.24 | 44.61 | 1.53 | 7.51 |
| 512×512 noise | 9595.1 | 526,862 | 3.53 | 46.35 | 2.82 | 8.95 |
| 512×512 pattern | 14,514 | 571,959 | 3.55 | 46.34 | 2.84 | 8.88 |
| 640×480 noise | 15,986 | 485,636 | 3.89 | 46.86 | 3.18 | 9.14 |
| 1024×1024 noise | 26,364 | 638,459 | 6.64 | 54.82 | 5.93 | 12.80 |

<details>
<summary>Rust allocations, throughput and operating system counters</summary>

Each heap column is in bytes. The allocation counts separate new allocations and reallocations. Growth sums requests plus positive resize increments. Output is live heap held by the returned value.

| Input | Input B | First peak | Warm peak | Alloc / realloc | Growth | Output |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 12,288 | 214,996 | 214,996 | 1097 / 56 | 411,029 | 1,072 |
| 512×512 noise | 786,432 | 528,864 | 528,864 | 1246 / 69 | 1,615,374 | 1,104 |
| 512×512 pattern | 786,432 | 528,864 | 528,864 | 1398 / 77 | 1,721,009 | 2,064 |
| 640×480 noise | 921,600 | 878,896 | 851,204 | 1084 / 59 | 2,011,878 | 640 |
| 1024×1024 noise | 3,145,728 | 1,590,356 | 1,538,172 | 935 / 49 | 3,693,438 | 560 |

The first call includes lazy initialization. The last two columns count minor page faults and involuntary context switches across the CPU batch. The rate uses the supplied input bytes.

| Input | First µs | MiB/s | User µs | System µs | CPU use | Batch calls | Faults | Switches |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 5893.9 | 2.04 | 5646.9 | 0 | 100.01% | 8 | 168 | 0 |
| 512×512 noise | 15,060 | 71.55 | 9595.1 | 0 | 100.01% | 7 | 0 | 0 |
| 512×512 pattern | 11,517 | 71.00 | 14,514 | 0 | 100.01% | 7 | 0 | 0 |
| 640×480 noise | 12,465 | 78.71 | 15,986 | 0 | 98.26% | 7 | 0 | 10 |
| 1024×1024 noise | 18,878 | 181.3 | 26,362 | 1.86 | 99.96% | 7 | 0 | 3 |

Initial RSS includes the input. Private memory and the mapped stack are end-of-batch values. Retained bytes count live heap after dropping the first result, including any lazy tables.

| Input | Initial RSS MiB | End RSS MiB | Private MiB | Mapped stack KiB | Retained B |
| --- | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 1.82 | 2.24 | 1.46 | 132 | 3,280 |
| 512×512 noise | 2.55 | 3.53 | 2.75 | 132 | 24,264 |
| 512×512 pattern | 2.68 | 3.55 | 2.77 | 132 | 27,280 |
| 640×480 noise | 2.80 | 3.89 | 3.11 | 132 | 27,692 |
| 1024×1024 noise | 4.91 | 6.64 | 5.87 | 132 | 52,184 |

Disk traffic, block I/O operations and scheduling counters below cover the full CPU batch. Swap is measured at the end.

| Input | Read B | Write B | Blocks in / out | Major faults | Voluntary switches | Swap KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 pattern | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 640×480 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 1024×1024 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |

</details>

### `hash_imagehash5` and ImageHash 5.0.3

All 5 outputs matched. Rust had a lower median in 5 of 5 cases. Each row uses 51 warm Rust calls and 11 reference calls. A ratio above 1 favors Rust.

| Input | v6 µs | v7 µs | v7 p95 µs | Ref µs | Ref p95 µs | Ref / Rust | Calls/s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 4975.5 | 5775.0 | 11,468 | 978,114 | 1,157,245 | 169.370× | 173.2 |
| 512×512 noise | 8457.1 | 9663.0 | 14,295 | 1,121,649 | 1,965,132 | 116.077× | 103.5 |
| 512×512 pattern | 8968.2 | 9928.7 | 16,860 | 1,143,882 | 2,623,303 | 115.209× | 100.7 |
| 640×480 noise | 8666.0 | 10,129 | 16,407 | 1,036,383 | 2,098,101 | 102.315× | 98.72 |
| 1024×1024 noise | 13,743 | 16,281 | 23,890 | 1,995,636 | 4,422,437 | 122.571× | 61.42 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 6755.8 | 790,464 | 2.30 | 44.57 | 1.58 | 7.51 |
| 512×512 noise | 10,577 | 1,280,191 | 3.47 | 46.58 | 2.75 | 8.95 |
| 512×512 pattern | 10,046 | 1,269,216 | 3.48 | 46.34 | 2.76 | 8.88 |
| 640×480 noise | 10,750 | 1,245,343 | 3.83 | 47.13 | 3.11 | 9.14 |
| 1024×1024 noise | 24,747 | 2,151,289 | 6.66 | 54.48 | 5.93 | 12.80 |

<details>
<summary>Rust allocations, throughput and operating system counters</summary>

Each heap column is in bytes. The allocation counts separate new allocations and reallocations. Growth sums requests plus positive resize increments. Output is live heap held by the returned value.

| Input | Input B | First peak | Warm peak | Alloc / realloc | Growth | Output |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 12,288 | 214,996 | 214,996 | 1097 / 56 | 411,029 | 1,072 |
| 512×512 noise | 786,432 | 528,864 | 528,864 | 1246 / 69 | 1,615,374 | 1,104 |
| 512×512 pattern | 786,432 | 528,864 | 528,864 | 1398 / 77 | 1,721,009 | 2,064 |
| 640×480 noise | 921,600 | 878,896 | 851,204 | 1084 / 59 | 2,011,878 | 640 |
| 1024×1024 noise | 3,145,728 | 1,590,356 | 1,538,172 | 935 / 49 | 3,693,438 | 560 |

The first call includes lazy initialization. The last two columns count minor page faults and involuntary context switches across the CPU batch. The rate uses the supplied input bytes.

| Input | First µs | MiB/s | User µs | System µs | CPU use | Batch calls | Faults | Switches |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 6108.3 | 2.03 | 6755.8 | 0 | 99.93% | 8 | 168 | 1 |
| 512×512 noise | 9633.9 | 77.62 | 10,577 | 0 | 99.84% | 7 | 0 | 2 |
| 512×512 pattern | 10,046 | 75.54 | 10,046 | 0 | 100.01% | 7 | 0 | 0 |
| 640×480 noise | 9858.4 | 86.77 | 10,750 | 0 | 100.01% | 7 | 0 | 0 |
| 1024×1024 noise | 18,695 | 184.3 | 24,734 | 13.43 | 99.99% | 7 | 0 | 1 |

Initial RSS includes the input. Private memory and the mapped stack are end-of-batch values. Retained bytes count live heap after dropping the first result, including any lazy tables.

| Input | Initial RSS MiB | End RSS MiB | Private MiB | Mapped stack KiB | Retained B |
| --- | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 1.81 | 2.30 | 1.52 | 132 | 3,280 |
| 512×512 noise | 2.43 | 3.47 | 2.69 | 132 | 24,264 |
| 512×512 pattern | 2.61 | 3.48 | 2.70 | 132 | 27,280 |
| 640×480 noise | 2.75 | 3.83 | 3.05 | 132 | 27,692 |
| 1024×1024 noise | 4.93 | 6.66 | 5.88 | 132 | 52,184 |

Disk traffic, block I/O operations and scheduling counters below cover the full CPU batch. Swap is measured at the end.

| Input | Read B | Write B | Blocks in / out | Major faults | Voluntary switches | Swap KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 pattern | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 640×480 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 1024×1024 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |

</details>

<details>
<summary>Measurement method</summary>

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. First call reports one cold measurement. A separate CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable records live heap bytes above the pre-call baseline. The input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the cases and reference versions shown.

</details>

<details>
<summary>Other implementations in the earlier benchmark</summary>

The following timings come from the previous comparison on its standard input. They are kept separate because the measurement sessions and some output formats differ.

| Earlier input | Implementation | Median µs | p95 µs | Output or scope |
| --- | --- | ---: | ---: | ---: |
| RGB 640×480 | Independent Pillow 13 + SciPy 1.17 | 15,132 | 19,199 | same output |

</details>

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## References

- <https://github.com/JohannesBuchner/imagehash>
- <https://github.com/python-pillow/Pillow/blob/13.0.0/src/libImaging/Resample.c>

## Origin and license

Original Rust implementation at revision `cf2593cf24a7f5633393ce2afda87690086749eb`. See [AGPL-3.0-or-later](https://github.com/3esmit/perceptual-crop/blob/f4009b46ac45c23831df40fa640f4fccc21f2175/LICENSE).
