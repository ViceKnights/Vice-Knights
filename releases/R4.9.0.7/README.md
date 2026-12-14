# Vice Knights VI 4.9.0.7

[Download the Windows launcher source](./Vice-Knights-VI-4.9.0.7-source.zip)

The standalone preview builds on Windows x64 with stable MSVC Rust, Visual Studio C++ Build Tools and the Windows SDK. Extract the ZIP and run these commands from the folder containing Cargo.toml.

```powershell
cargo test --locked
cargo build --release --locked
.\target\release\ViceKnights.exe
```

**Play opens a demonstration.** No game files, executables or private media are included. The optional runtime patch requires a matching source checkout. See the included README for patch order, settings and test conditions.

- F11 selects borderless fullscreen or windowed gameplay. The integrated launcher requests uncapped presentation in menus and gameplay.
- The runtime loading panel shows pipeline progress, shader activity and archive reads.
- The runtime releases old overlay buffers after GPU use. An opt-in adaptive cache reduces retained archive data under RAM pressure.

The extracted preview built successfully and passed all 12 tests. The integrated build passed 107 launcher tests, 42 focused graphics tests and 54 storage tests. Eleven additional storage tests were skipped. Separate overlay and archive tests each ran 100 cycles. Sustained gameplay memory use and 60 FPS remain unverified.

**ZIP SHA-256** `6535de02c68d80191f9477e3505240b6b2152ad4a7a8f8f76310ff91a6a866fd`
