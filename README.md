# crop

Version 0.1.0

Crop-resistant image hashing in Rust using connected regions and horizontal dHash.

| API | Reference | Median time saved | Speedup range | Rust faster | Exact matches |
| --- | --- | ---: | ---: | ---: | ---: |
| `hash` | ImageHash 4.3.2 | **97.99%** | 36.66×–65.34× | 5/5 | 5/5 |
| `hash_imagehash5` | ImageHash 5.0.3 | **99.14%** | 102.31×–169.37× | 5/5 | 5/5 |

Each case counts equally in the median. [See per-input timings and resource use](#performance).

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/rust-crop.git --branch main crop
```

```rust
use crop::Rgb;

let rgb = vec![127; 64 * 64 * 3];
let image = Rgb { width: 64, height: 64, pixels: &rgb };
let signature = crop::hash(&image).unwrap();
```

Pass one decoded `Rgb` image with each dimension between 1 and 1024 pixels. Supply exactly `width * height * 3` bytes of packed RGB8 in row-major order, with orientation already applied.

The `Vec<String>` holds one 64-bit hexadecimal dHash per region. Preserve order and duplicates. Match regions by Hamming distance and consider both match count and distance.

The algorithm finds connected regions larger than 500 pixels in a smoothed 300×300 thumbnail. It hashes the corresponding boxes in the input image and falls back to the full image when no region qualifies.

Use `hash` for ImageHash 4.3.2. For ImageHash 5.0.3 use `hash_imagehash5`, which skips boxes that round to zero area and falls back to the full image when none remain. The 4.3.2 API retains a zero dHash for each empty box.

## Release builds

The [release workflow](.github/workflows/release.yml) builds and tests this package with Rust 1.90.0 on Linux and macOS (x86-64 and ARM64) and Windows (x86-64 MSVC). Pull requests and manual runs produce one archive per target in GitHub Actions.

Every target uses the same generated `Cargo.lock` for a given run. Each archive contains the source tree and lockfile in `source/`, the library and its Rust dependencies in `lib/`, and the compiler details in `rustc.txt`. Prebuilt `.rlib` files require the matching target and Rust toolchain. To rebuild from source, run `cargo build --release --locked --all-features` in `source/`.

Pushing a new tag matching the package version (for example, `v1.2.3` for version `1.2.3`) creates a draft GitHub release with all five archives and `SHA256SUMS` after all builds pass. Review the draft before publishing.

## Performance

Times are medians per call. Time saved is the difference between the reference and Rust times divided by the reference time. Speedup is the reference time divided by the Rust time. Values above 1× favor Rust.

### `hash` vs. ImageHash 4.3.2

| Input | Time vs. reference | Speedup | Rust (µs) | Reference (µs) |
| --- | ---: | ---: | ---: | ---: |
| 64×64 noise | **98.47% less** | 65.34× | 5,731.156 | 374,458.904 |
| 512×512 noise | **97.99% less** | 49.85× | 10,481.83 | 522,523.267 |
| 512×512 pattern | **98.18% less** | 54.90× | 10,563.413 | 579,880.894 |
| 640×480 noise | **97.65% less** | 42.56× | 11,166.8 | 475,270.628 |
| 1024×1024 noise | **97.27% less** | 36.66× | 16,544.284 | 606,452.984 |

### `hash_imagehash5` vs. ImageHash 5.0.3

| Input | Time vs. reference | Speedup | Rust (µs) | Reference (µs) |
| --- | ---: | ---: | ---: | ---: |
| 64×64 noise | **99.41% less** | 169.37× | 5,775.026 | 978,114.101 |
| 512×512 noise | **99.14% less** | 116.08× | 9,662.95 | 1,121,648.693 |
| 512×512 pattern | **99.13% less** | 115.21× | 9,928.72 | 1,143,881.641 |
| 640×480 noise | **99.02% less** | 102.31× | 10,129.366 | 1,036,383.32 |
| 1024×1024 noise | **99.18% less** | 122.57× | 16,281.479 | 1,995,635.961 |

<details>
<summary>hash — latency, throughput, CPU, memory, allocations and I/O</summary>

Each row uses 51 warm Rust calls and 11 reference calls. CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations.

| Input | Rust p95 µs | Ref p95 µs | Rust calls/s |
| --- | ---: | ---: | ---: |
| 64×64 noise | 9426.2 | 529,154 | 174.5 |
| 512×512 noise | 15,451 | 813,956 | 95.40 |
| 512×512 pattern | 21,200 | 643,316 | 94.67 |
| 640×480 noise | 24,075 | 779,454 | 89.55 |
| 1024×1024 noise | 28,393 | 995,515 | 60.44 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 5646.9 | 400,204 | 2.24 | 44.61 | 1.53 | 7.51 |
| 512×512 noise | 9595.1 | 526,862 | 3.53 | 46.35 | 2.82 | 8.95 |
| 512×512 pattern | 14,514 | 571,959 | 3.55 | 46.34 | 2.84 | 8.88 |
| 640×480 noise | 15,986 | 485,636 | 3.89 | 46.86 | 3.18 | 9.14 |
| 1024×1024 noise | 26,364 | 638,459 | 6.64 | 54.82 | 5.93 | 12.80 |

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

<details>
<summary>hash_imagehash5 — latency, throughput, CPU, memory, allocations and I/O</summary>

Each row uses 51 warm Rust calls and 11 reference calls. CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations.

| Input | Rust p95 µs | Ref p95 µs | Rust calls/s |
| --- | ---: | ---: | ---: |
| 64×64 noise | 11,468 | 1,157,245 | 173.2 |
| 512×512 noise | 14,295 | 1,965,132 | 103.5 |
| 512×512 pattern | 16,860 | 2,623,303 | 100.7 |
| 640×480 noise | 16,407 | 2,098,101 | 98.72 |
| 1024×1024 noise | 23,890 | 4,422,437 | 61.42 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 6755.8 | 790,464 | 2.30 | 44.57 | 1.58 | 7.51 |
| 512×512 noise | 10,577 | 1,280,191 | 3.47 | 46.58 | 2.75 | 8.95 |
| 512×512 pattern | 10,046 | 1,269,216 | 3.48 | 46.34 | 2.76 | 8.88 |
| 640×480 noise | 10,750 | 1,245,343 | 3.83 | 47.13 | 3.11 | 9.14 |
| 1024×1024 noise | 24,747 | 2,151,289 | 6.66 | 54.48 | 5.93 | 12.80 |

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

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process used one logical CPU. Different inputs could run concurrently.

Noise uses NumPy 2.3.5 with a fresh default_rng(51979) for each RGB size. The pattern combines gradients, XOR and products of pixel coordinates. Rust returns hexadecimal strings. The reference timing excludes conversion to hexadecimal.

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. The CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable measures live heap bytes above the pre-call baseline. Input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the inputs and reference profiles shown.

</details>

## Implementation notes

A 3×3 median exceeds 128 exactly when at least five samples do, so Rust counts those samples directly. Flood fill tracks each region’s area and bounding box in a padded mask, and successive crops share a reusable pixel buffer. For a 2×1 image with gray levels 255 and 129, `hash` returns two zero hashes and `hash_imagehash5` returns one. The latter skips the empty box and keeps the zero hash of the nonempty region.

### Lossless index storage

An index can store each 16-digit hexadecimal value as 8 bytes, halving the payload. Keep the original byte order and restore leading zeros when formatting the string. Preserve the sequence order and all associated metadata.

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## References

- <https://github.com/JohannesBuchner/imagehash>
- <https://github.com/python-pillow/Pillow/blob/13.0.0/src/libImaging/Resample.c>

## Origin and license

This Rust implementation is licensed under [AGPL-3.0-or-later](https://github.com/3esmit/rust-crop/blob/main/LICENSE).
