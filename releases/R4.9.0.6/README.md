# Vice Knights 4.9.0.6

[Source patch](Vice-Knights-R46-to-4906.patch) · [Example settings](ViceKnights.native4k.example) · [Checksums](SHA256SUMS.txt) · [Changelog](CHANGELOG.md)

This is a Windows x64 source update for the native launcher and renderer. It goes directly from the [R4.6 source layout](../R4.6/) to 4.9.0.6. You need a matching local R4.6 tree. The R4.6 patch itself requires R4.5. A checkout of this public repository alone cannot build the game.

## Startup

**Play** uses the runtime cache. **Preload + Play** first asks the Direct3D device to accept the persisted library and checks for a compatible, decodable translation from the recorded shader book. When both checks pass, the launcher skips the full shader scan and offline pipeline warm-up. New or mismatched pipelines can still cost time on first use. Manual preload from F1 or the command line remains available for repairs. Keep the native launcher's cache directory between starts.

The renderer handles a full 32-thread compute group reading a lane mask on a 32-lane host when it can establish convergence. One previously rejected adaptive shadow compute input translated and passed hardware pipeline creation on an RTX 4080 SUPER in a focused test. Output parity is unverified. All 195 geometry-stage variants still require input and output handling. No placeholder or forced-success path is included.

The launcher draws an original gradient VI and supports an optional 45-second, five-scene movie in addition to the original 27-second format. Supply your own local media. No game data, compiled shaders, caches, executable, personal artwork, music or saves are included.

## Build

Use a clean matching source tree with LF line endings. Copy the patch into the source root and run these commands there in PowerShell. The build needs the pinned Rust toolchain, Visual Studio C++ build tools, Windows SDK and locally available locked dependencies.

```powershell
git apply --check .\Vice-Knights-R46-to-4906.patch
git apply .\Vice-Knights-R46-to-4906.patch
$env:RUSTFLAGS = '-C target-cpu=native'
cargo build --locked --offline --profile diag -p victory --bin ViceKnights --features diagnostics,vk-launcher
cargo test --locked --offline -p victory-gpu --lib --features diagnostics startup_cache_tests
cargo test --locked --offline -p victory --bin ViceKnights --features diagnostics,vk-launcher
```

The patch was applied and reversed against the matching local tree. All 19 resulting files matched after LF normalization. The four file hashes from the public R4.6 patch were checked against the baseline.

## Performance limits

The optional example profile requests native 3840 × 2160 DLAA with frame generation off. The 60 FPS setting is a cap. The 4,096 MiB archive payload limit uses system RAM and grows on demand. Choose 128 MiB when memory is tight. Large caches can increase memory pressure.

A captured archive workload returned identical bytes in both configurations. Increasing the ceiling from 128 to 4,096 MiB served 17,821 repeat reads instead of 8,615 in the city subset. Median time in six paired warm replays rose from 682.4 to 715.7 ms. This result does not establish a gameplay speedup. Native 4K60 remains unverified.

December 12, 2026 · GPL-3.0-or-later · Retain the [license](../../LICENSE) and [upstream credits](../../PROVENANCE.md).
