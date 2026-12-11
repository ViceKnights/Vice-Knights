# Vice Knights R4.6 | Native performance launcher

Windows x64 • Version 4.6.0.1 • December 11, 2026 • GPL-3.0-or-later

This patch is an incremental change for a local R4.5 development tree with the cinematic launcher and native DLAA path already present. A clean upstream ReVIctory checkout lacks those prerequisites. The patch retains the existing engine, game data path, platform checks and preload worker. The example profile is for a GeForce RTX 4080 SUPER. It has no account or game data.

## Changes

- Select 2560 × 1440 or 3840 × 2160 in the cinematic launcher with **R**. Use **F** to cycle 60, 90 and 120 FPS. The default at startup is 1440p and 60 FPS.
- **Play** and **Preload + Play** take the selected profile into the runtime. Native DLAA uses matching input and output dimensions. Frame generation is off. The choices are upper limits. Low-draw startup frames use a separate pacing threshold.
- The example enables existing parallel preparation, avoids adding read-only descriptor checks back to the next update queue, and leaves 12% of the reported GPU budget outside the indexed texture allowance. Other resources can still fill that space. Surface filtering is set to 8×.
- The diagnostic launcher can start the regular Play path after five seconds. This requires a diagnostic build, an isolated test data copy, and explicit environment settings. Leave these variables unset during normal play.

## Build and verify

Start at the root of a copy of the R4.5 source with LF line endings and the existing local build prerequisites. Keep the example next to the patch. The private media, game, SDKs, original launcher resources and driver caches must remain local.

```powershell
git apply --check .\Vice-Knights-R46.patch
git apply .\Vice-Knights-R46.patch
$env:CARGO_PROFILE_DIAG_LTO = 'thin'
$env:CARGO_PROFILE_DIAG_CODEGEN_UNITS = '4'
$env:CARGO_PROFILE_DIAG_OPT_LEVEL = '3'
$env:CARGO_PROFILE_DIAG_DEBUG = '0'
$env:RUSTFLAGS = '-C target-cpu=native'
cargo build --offline --locked --profile diag -j 8 -p victory --features diagnostics,vk-launcher --bin ViceKnights
cargo test --offline --locked --profile diag -j 6 -p victory --features diagnostics,vk-launcher --bin ViceKnights
```

Use the binary on the machine it was compiled for. In a separate installation folder, the local sidecars use the same stem as the executable. The existing .game file points at the game directory, the .mp4 supplies the private reel, and the settings example becomes ViceKnights.native4k after hardware review. The cache directory belongs to this installation. Keep original settings, saves and caches separate during testing.

## Benchmark protocol

Use a fresh working directory per trial. Set VICTORY_HOME and VK_EVIDENCE_DIR to the test directory and VICTORY_DATA_DIR to a throwaway data copy. With VK_BENCHMARK_PLAY set to 1440@120 or 4k@60, start the executable without arguments. Verify the cinema log and the actual input, output, DLAA, frame interval and frame generation state in the runtime log. Test overrides on these runs came from an isolated home settings file without the adjacent settings sidecar. The installed profile contains no automation or input replay.

Measure full telemetry intervals from 38 to 68 seconds after the first report of at least 500 draws per frame. Exclude the left boundary's count. Divide the remaining rendered frames by elapsed wall time. Require matching DLAA evaluation totals, zero reported fallback or failure, and native input and output sizes. Track window focus and long frames separately. The GPU timer includes presentation copies. CPU and GPU timings overlap.

## City measurements

**Native 4K60 and 1440p60–120 remain below target.** The same city save was loaded under isolated test homes. These are short background-window diagnostics on one RTX 4080 SUPER. The game was never the foreground window during the sampled intervals. The player was stationary with neutral input. These numbers cannot establish performance during a foreground drive.

| Build and profile | Cap | Rendered frames | Seconds | FPS | Frames over 100 ms | Median GPU ms | Median CPU prep ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| R4.5 1440p reference | 120 | 324 | 28.153 | 11.51 | 66 | 41.50 | 37.9 |
| R4.6 1440p | 120 | 483 | 28.042 | 17.22 | 17 | 35.45 | 29.9 |
| R4.6 4K | 60 | 433 | 28.623 | 15.13 | 21 | 59.50 | 25.8 |
| R4.6 4K lighter test | 60 | 447 | 28.808 | 15.52 | 18 | 57.50 | 24.7 |

The comparison uses the same 30-second requested window for each run and counts only whole reporting intervals. The original 35-second requests for R4.6 1440p and the lighter 4K trial had a one-count difference between rendered frames and DLAA evaluations, in opposite directions. The shorter windows above passed the original checks unchanged, including matching DLAA counts. The standard 4K trial also passed the longer check with 510 frames and 510 evaluations over 33.699 seconds at 15.13 FPS.

- At 1440p the median descriptor scan went from 41.5 to 12.2 ms. Median time blocked on that pass fell from 28.8 to 6.9 ms. The reference used a direct diagnostic launch. All R4.6 city runs used timed Play in the cinematic launcher. CPU compilation flags, cache state, memory pressure and runtime options differed. One trial per configuration cannot isolate the effect of each change.
- The standard 4K trial used a median of 15,407 MiB of device memory system-wide. Median sampled GPU utilization was 99%. Only 519 MiB of free system RAM remained at the median. The GPU alone took about 3.6 times the 16.67 ms frame budget for 60 FPS. The 120 FPS budget is 8.33 ms.
- The lighter test changed only the test copy of graphics settings, including shadows, grass and water reflections. It also used the original sampler requests and two texture readback switches. The observed 0.39 FPS difference is too small to support changing defaults on this evidence. Whether every game-side option took effect is unverified.
- The runtime still reported skipped draws and dispatches. In the standard 4K sample the median report showed 307 direct and 1,003 indirect omissions, with 1,002 omissions attributed to ray-tracing passes without a structure builder. Complete visual parity remains unverified. The tests measured existing rendering behavior and made no changes to NPC generation or simulation.
- The next performance test should capture a repeatable foreground driving route with per-pass GPU timestamps. The focus is on the most expensive GPU passes, copy traffic, and visual correctness. Frame limits and shader caching alone cannot close this gap.

## Verification

The launcher suite passed all 101 tests, including every resolution and frame limit combination. The targeted GPU run passed all 119 enabled tests. An optional slot-partition benchmark was run separately and passed. It measured 29.887 µs for the full scan and 11.1 µs for the word-mask scan per partition. These microbenchmark timings measure a single operation.

The initial parallel GPU suite passed 1,222 tests, failed three and ignored 84. Both memory-reclamation cases passed on a single-threaded retry. A stack-trace check still failed to find the expected function name in the optimized build without debug symbols. No checks were weakened. To run with symbols on the GPU test crate, use the same build environment and the command below.

```powershell
cargo --config 'profile.diag.package.victory-gpu.debug=1' test --offline --locked --profile diag -j 6 -p victory-gpu --features diagnostics --lib -- --test-threads=1
```

The serial GPU suite with debug symbols passed 1,225 tests with zero failures and 84 ignored. The two memory-reclamation failures in parallel remain a reproducibility concern. The diagnostic test binary is separate from the installed launcher.
