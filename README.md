![Vice Knights](assets/vice-knights-banner.png)

# Vice Knights

## [Vice Knights VI 4.9.0.10](releases/R4.9.0.10/) · Windows launcher preview

[Download the launcher source](https://github.com/ViceKnights/Vice-Knights/raw/refs/heads/main/releases/R4.9.0.10/Vice-Knights-VI-4.9.0.10-source.zip) · [Build instructions and SHA-256](releases/R4.9.0.10/) · [PortWatch launcher page](https://portwatch-vi.xyz/mods/#vice-knights-vi)

Press **2** for 1440p Balanced or **4** for 4K Quality. The new **Preset** selector shows **Custom** when you change settings. You can try both profiles without changing your saved settings. The extracted source passed 15 tests and built on Windows x64.

**Play opens a loading demonstration.** The gameplay runtime remains private. The public preview has no gameplay FPS result or PortWatch Lab ranking.

## City measurements · December 16, 2026

The latest verified stationary city sample averaged **23.79 rendered FPS** over 58.33 seconds. We used a Ryzen 7 9800X3D, GeForce RTX 4080 SUPER and Series X settings. DLSS Quality rendered at 2560 × 1440 and Balanced at 2227 × 1252. Both output 3840 × 2160 with ray tracing and frame generation off.

| Private build | DLSS | Rendered FPS | Frames | Seconds | Frames over 100 ms |
| --- | --- | ---: | ---: | ---: | ---: |
| `9e3af3e` | Quality | 23.79 | 1,388 | 58.33 | 7 |
| `8034479` | Quality | 22.99 | 1,366 | 59.41 | 12 |
| `eea24e0` | Quality | 19.43 | 1,156 | 59.50 | 51 |
| `8034479` | Balanced | 24.89 | 1,472 | 59.14 | 4 |
| `eea24e0` | Balanced | 25.49 | 1,508 | 59.17 | 4 |

Each row covers one foreground sample from a private development build. Available memory and background activity varied. These runs do not establish sustained driving performance or qualify as Lab scores.

## City gameplay measurements · December 15, 2026

We measured rendered frames on a Ryzen 7 9800X3D and GeForce RTX 4080 SUPER. DLSS Balanced rendered at 2227 × 1252 and output 3840 × 2160. Frame generation was off. Both runs used the same private runtime and a 40-second warmup.

| Memory scan | Rendered FPS | Frames | Seconds | Mean frame time | Frames over 100 ms | Foreground checks |
|---|---:|---:|---:|---:|---:|---:|
| Separate scans | **22.4933** | 1,331 | 59.1731 | 44.46 ms | 7 | 29/29 |
| Combined scan | **22.1839** | 1,293 | 58.2856 | 45.08 ms | 6 | 28/28 |

All 2,624 frames matched successful DLSS evaluations and accepted presentations. None met the 16.67 ms budget for 60 rendered FPS. The camera turned toward the street during the combined run, and available memory differed between runs. This pair cannot establish which scan is faster.

## [Vice Knights VI 4.9.0.7](releases/R4.9.0.7/)

[Download the standalone launcher source](releases/R4.9.0.7/Vice-Knights-VI-4.9.0.7-source.zip) · [Build steps and test results](releases/R4.9.0.7/)

The Windows preview builds independently. Play opens a loading demonstration. The optional runtime patch adds an uncapped profile, fullscreen selection, live pipeline progress and memory fixes. It requires a matching runtime checkout. No game files or private media are included. The standalone preview has no gameplay FPS measurement.

## 4.9.0.6 — Experimental launcher and streaming update

[Source patch, build instructions and checksums](releases/R4.9.0.6/) · [Changelog](releases/R4.9.0.6/CHANGELOG.md)

This update requires a matching R4.6 source tree. It checks the saved pipeline library before repeating launcher preload, adds an optional 4 GiB system RAM cache and supports five-scene launcher reels. One adaptive shadow compute shader now passes pipeline creation. The 195 geometry shaders and native 4K60 target remain open. No game files, executable or personal media are included.

## R4.6 — Native performance launcher

[Source patch](releases/R4.6/Vice-Knights-R46.patch) · [Build instructions and test results](releases/R4.6/README.md) · [Example profile](releases/R4.6/ViceKnights.native4k.example) · [Changelog](releases/R4.6/CHANGELOG.md)

The cinematic launcher now offers native 1440p and 4K with 60, 90 and 120 FPS limits. Use **R** for resolution and **F** for the frame limit. The patch requires the local R4.5 launcher source. It cannot be applied directly to a stock ReVIctory checkout or the R4.2 patch set below.

| Native DLAA | Rendered FPS | Frames over 100 ms |
| --- | ---: | ---: |
| 1440p | 17.22 | 17 |
| 4K | 15.13 | 21 |

These short, stationary city samples ran in the background on an RTX 4080 SUPER with frame generation off. The runtime reported skipped draws and dispatches. **Native 4K60 remains a goal.** The [measurement notes](releases/R4.6/README.md#city-measurements) cover test conditions and the remaining rendering issues.

## R4.2 — Native DXR diagnostics and dynamic acceleration structures

**Modified:** 2026-12-11
**Contribution:** Vice Knights
**License:** GNU GPL v3 or later, retaining upstream notices and attributions. See `LICENSE`.

This is a source patch and benchmark report, not a standalone engine, executable, or game distribution. It targets a local development baseline of the VIctory/ReVIctory GPU crate. No title files, proprietary game code, game assets, keys, or binaries are included.

## Changes

- Native D3D12 DXR bootstrap, BLAS/TLAS postbuild and translated indexed-instance correctness tests.
- Diagnostic tracking of native acceleration-structure recording, submission and fence completion on synchronous, deferred and split-sender paths.
- Fence retirement and device-loss checks; isolated regression fixtures.
- A 3840 x 2160 synthetic ray-query scene and warm single-flight/triple-flight comparison with independent outputs and timestamp slots.
- No claim that the multi-flight diagnostic is a production frame scheduler change.

## R4.1 validation

Windows, NVIDIA GeForce RTX 4080 SUPER, D3D12 hardware adapter, 2026-12-11.

- `cargo check --locked --offline -j 2 -p victory-gpu --no-default-features`: passed (7.97 s).
- Debug multi-flight test: passed, 72 warm dispatches, 597,196,800 checked ray queries.
- Optimized diagnostic build: passed, opt-level 2, LTO off, 16 codegen units.
- Optimized multi-flight test: passed, another 72 warm dispatches and 597,196,800 checked ray queries.
- Default diagnostic regression: 1,225 passed, 0 failed, 82 ignored (78.28 s). The ignored tests require separate opt-in or hardware conditions; the multi-flight test was exercised separately.

Synthetic scene: 16,384 unique triangles, 64 instances, 1,048,576 instanced triangles, 8,294,400 ray queries per warm dispatch (half hits, half misses). Each configuration ran three rounds of 12 dispatches.

| Round | Depth 1 (ms/dispatch) | Depth 3 (ms/dispatch) |
|---|---:|---:|
| 1 | 4.392692 | 3.655933 |
| 2 | 4.077483 | 3.858025 |
| 3 | 4.466708 | 3.760833 |
| Median of round averages | 4.392692 | 3.760833 |

The optimized comparison reduced measured per-dispatch submission/retirement time by 14.38%. CPU verification is excluded from the timing. Three outstanding host submissions were observed; this is not a claim that three GPU ray kernels ran simultaneously. The debug and optimized runs together checked 1,194,393,600 warm ray queries.

These are synthetic tests on one adapter, not gameplay FPS or evidence of native 4K60. No production performance claim is made.

## R4.2 validation — December 11, 2026

R4.2 adds a diagnostic comparison of the existing BLAS rebuild/refit paths
with changing vertices and instance transforms. Both modes rebuild TLAS.
All four hardware runs passed (debug and optimized, 12 frames per mode).
The full regression passed: **1,225 passed, 0 failed, 83 ignored**.

| Optimized metric | Rebuild | Refit |
|---|---:|---:|
| Mean GPU AS time (ms) | 0.261813 | 0.144752 |
| Mean GPU traversal time (ms) | 0.365408 | 0.366733 |
| Median host time (ms) | 5.511750 | 5.480250 |
| BLAS builds | 12 | 0 |
| BLAS refits | 0 | 12 |
| TLAS builds | 12 | 12 |
| Fallbacks | 0 | 0 |

The measured GPU AS time decreased by 44.71%, while median host time
decreased by 0.57%. R4.2 verified 398,131,200 warm ray queries, bringing
the combined R4.1 and R4.2 warm diagnostic count to 1,592,524,800.
No gameplay FPS or general speedup claim is made.

See [R4.2 benchmark report](benchmarks/R42.md) and
[per-frame data](benchmarks/R42-dynamic.csv).

## Base and source integrity

Local base commit: `4f246026c805097d56e85a568df0808fa7344e7c` (also in `BASE-COMMIT.txt`).

The cumulative R4.1 patch changes seven existing Rust files and adds one. The supplied base snapshot matched all seven preimage Git blob IDs. The patch applied cleanly to that snapshot, all eight postimage Git blob IDs matched, and reverse-apply preflight succeeded. The Windows hardware results above are from the supplied validation console output, not tests rerun by the reviewer.

R4.1 patch SHA-256: `e75c7495704e5cbf994b4943bf73d5ee100bb67bf706532f694c80b9fcd7b1ab`

R4.2 is an incremental patch on top of R4.1, modifying only
`crates/victory-gpu/src/hwrt.rs`. Its preimage Git blob matches the R4.1
postimage exactly. SHA-256: `188080c0e0e51505a8d2faf43dad4dbf7b6472782eac1860d8a9630c2c744cdc`.
Apply R4.1 first and R4.2 second. See `SHA256SUMS.txt`.

See `PROVENANCE.md` for credits and the unresolved public-baseline mapping. This source contribution should not be described as a verified upstream fork or a ready-to-merge PR.

## Reproduce

Use an authorized checkout of the exact local baseline with the required Rust toolchain and dependencies. Before applying, run:

```powershell
git apply --check .\Vice-Knights-R41.patch
git apply .\Vice-Knights-R41.patch
cargo check --locked --offline -j 2 -p victory-gpu --no-default-features
```

Use a fresh PowerShell session in the patched checkout for the hardware test:

```powershell
$env:VICTORY_D3D12_WARP = '0'
$env:VICTORY_D3D12_DEBUG = '0'
$env:VICTORY_TEST_DEBUG_LAYER = '0'
$env:VICTORY_HW_RT = '1'
$env:VICTORY_VK_HWRT_RECORD = '1'
$env:VICTORY_LATE_WAIT = '3'
$env:VICTORY_RELAY = '2'
$env:VICTORY_RELAY_COPY = '1'
$env:VICTORY_SUBMIT_SPLIT = '1'
$env:VICTORY_SEND_OWN = '1'
$env:CARGO_PROFILE_DIAG_LTO = 'off'
$env:CARGO_PROFILE_DIAG_CODEGEN_UNITS = '16'
$env:CARGO_PROFILE_DIAG_OPT_LEVEL = '2'
$env:CARGO_PROFILE_DIAG_DEBUG = '0'
cargo test --locked --offline -j 2 --profile diag -p victory-gpu --lib --features diagnostics hwrt::tests::vk_translated_4k_scene_multi_flight -- --exact --ignored --nocapture --test-threads=1
```

Close that session and use a clean session without experimental `VICTORY_*` settings for the default regression:

```powershell
cargo test --locked --offline -j 2 -p victory-gpu --lib --features diagnostics -- --test-threads=1 --nocapture
```

Independent reproduction requires a compatible public baseline or access to the exact authorized local base. This package does not provide that baseline.

For R4.2 apply the incremental patch after R4.1 and follow the [dynamic test instructions](benchmarks/R42.md).

## Development roadmap

| Milestone | Status |
|---|---|
| Native DXR and translated indexed geometry | Validated on RTX 4080 SUPER |
| R4.1 multi-flight benchmark | Validated |
| R4.2 dynamic BLAS rebuild/refit and TLAS updates | Validated on RTX 4080 SUPER |
| GPU-driven acceleration structure scheduling and clustered geometry | Research planned |
| Trinity and UniMemory integration | Research planned; not included |
| R4.6 native launcher controls | Verified at 1440p and 4K |
| Native 3840 × 2160 at 60 FPS | 15.13 FPS in the R4.6 background city sample |

See [CHANGELOG.md](CHANGELOG.md) for the milestone history and [PROVENANCE.md](PROVENANCE.md) for the exact limits of this contribution.

## Collaboration

Feedback from [ReVIctory](https://github.com/ReTerryDavis/ReVIctory) and NVIDIA HWRT contributors is welcome, especially on matching the local source baseline to a public revision, validating on additional adapters, and measuring real runtime bottlenecks. This is an independent research contribution, not an official upstream release. No proprietary title files, keys or binaries are included.
