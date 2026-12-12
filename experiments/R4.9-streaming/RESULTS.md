# Vice Knights R4.9 archive streaming experiment

Windows x64 · RTX 4080 SUPER · WD Blue SN580 NVMe · December 11, 2026

Version 4.9.0.2 reached **15.42 rendered FPS at native 3840 × 2160** in a background city run. The qualifying interval counted 627 frames and 627 successful DLAA evaluations over 40.651 seconds. Frame generation was off. The average frame took 64.83 ms. The 60 FPS target is 16.67 ms.

## How it reads the city

The optional `resident` reader serves the exact compressed bytes the game requests. It keys each chunk by the open archive, offset and length. Simultaneous requests for an identical range share one Windows file read. Recently used chunks stay in a 32 MiB cache. The largest eligible chunk is 1 MiB. The game still decodes every request, writes its original destination and signals through its existing queue. An evicted chunk can be loaded again. The example profile selects this reader in the cinematic launcher.

The older `ranges` reader retained chunks through 64 KiB in four size classes. The `handles` mode uses the existing Windows reader. The patch leaves `handles` as the engine default.

## Verification

| Check | Result |
| --- | --- |
| Complete native build | 4.9.0.2 built from the local R4.8 source. The measured executable SHA-256 was `b8d44a86c9baf60de7f550582b9a5867bee227ce79a967acd9ecc49ff0173eee`. |
| Game storage tests | 44 passed per mode for handles, ranges and resident. Each pass skipped 11 opt-in cases. |
| Concurrent reads | Six requests for the same range called the underlying loader once. A different chunk hashing to the same shard completed while the first loader was blocked. |
| Archive replay | All 118,550 requests and 3,935,221,985 input bytes matched an independent Windows reader. |
| City portion of that replay | The resident cache served 131,806,260 of 1,207,443,543 source bytes from memory. The earlier range cache served 12,979,140 bytes. |
| Warm input-only replay in 4.9.0.2 | Handles 591.884 ms and resident 680.370 ms, one pass per mode. |

On the moving route the resident reader completed 56,275 city file requests with zero read errors. Both readers loaded the same 25,156-step controller tape, save and warm pipeline snapshot. The earlier range-cache run issued 113,897 city file requests. Their differing workloads prevent a controlled gameplay speedup claim.

| Gameplay measurement | Earlier range cache | Resident reader |
| --- | ---: | ---: |
| Time from launcher to first city interval | 45.43 s | 49.87 s |
| Requested 50 s, rendered frames / successful evaluations | 753 / 752, excluded | 747 / 746, excluded |
| Requested 42 s, rendered frames / successful evaluations | 626 / 625, excluded | 627 / 627, 15.42 FPS |
| Foreground samples in the 42 s window | 0/20 | 0/19 |
| Frames over 100 ms in the 42 s window | 33 | 33 |
| Worker service time at the 95th percentile | 2 ms | 2 ms |

The valid resident window had a median of 6,673 draws per frame, 31.7 ms of CPU preparation, 53.4 ms in title GPU command lists and presentation, and 99% GPU utilization. These times overlap. The renderer reports skipped work. This experiment establishes byte correctness and local reuse. Native 4K60 during foreground gameplay is still open.

## Reproduce the public cache check

Use Python 3, Git and Rust/Cargo 1.89 or later. From this folder run:

```sh
python Test-RangeCache.py
```

The script extracts both production cache modules from the patch into a temporary Cargo project. It uses the included dependency lock and runs six tests without any game files. Add `--offline` when the pinned dependencies are cached. All six passed in a clean temporary project on Windows.

For the full launcher, start from the matching **R4.8 source checkout**. The public repository currently provides contribution patches and does not supply that baseline. An independent full game build from this repository alone remains unavailable.

```sh
git apply --check Vice-Knights-R49-resident.patch
git apply Vice-Knights-R49-resident.patch
cargo build --locked --profile diag -p victory --bin ViceKnights --features diagnostics,vk-launcher
```

The complete build uses x64 Windows, the source tree's Rust 1.98.1 toolchain, the Windows SDK and Visual Studio C++ build tools. Gameplay needs the user's own title installation and compatible NVIDIA runtime components. The measured local build used `RUSTFLAGS=-C target-cpu=native`. Place the example profile beside a separately built executable as `ViceKnights.native4k`, choose 3840 × 2160 and 60 in the launcher, then press Play.

[Source patch](Vice-Knights-R49-resident.patch) · [Portable test](Test-RangeCache.py) · [Dependency lock](RangeCache.Cargo.lock) · [Example launcher profile](ViceKnights.native4k.example)
