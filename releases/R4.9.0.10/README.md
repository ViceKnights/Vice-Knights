# Vice Knights VI 4.9.0.10

[Download the Windows launcher source](https://github.com/ViceKnights/Vice-Knights/raw/refs/heads/main/releases/R4.9.0.10/Vice-Knights-VI-4.9.0.10-source.zip) · [View the ZIP on GitHub](./Vice-Knights-VI-4.9.0.10-source.zip)

**Play and Preload + Play open a loading demonstration.** This standalone preview runs without a game installation. The working gameplay runtime remains private. The ZIP contains no game files, executables, runtime patches, saves or personal media.

## Try the new presets

Click **Preset** or press **2** or **4** in the menu. Both profiles show uncapped presentation with frame generation and the FPS display off.

| Key | Output | Image quality | Window setting | RAM cache |
| --- | --- | --- | --- | --- |
| **2** | 2560 × 1440 | DLSS Balanced | Borderless fullscreen | 2 GiB |
| **4** | 3840 × 2160 | DLSS Quality | Windowed | 128 MiB |

The preview starts with 1440p Balanced unless you supply a settings file. Change a value and the selector shows **Custom** until your settings match a preset again. The preview never writes back to your settings file. Choosing **4** only changes the preview. It does not run PresentMon or measure gameplay FPS.

## Build the preview

Use stable Rust for Windows x64 MSVC with edition 2024 support, Visual Studio C++ Build Tools and the Windows SDK. Extract the ZIP and open PowerShell in the folder containing `Cargo.toml`.

```powershell
cargo test --locked
cargo build --release --locked
.\target\release\ViceKnights.exe
```

We extracted the release ZIP, ran all 15 tests successfully and built the release executable on Windows x64. Both Windows version fields read **4.9.0.10**. The Rust package version is 4.9.10.

**ZIP SHA-256** `8b620ab61d26c7b5c1368e07fd8adc85970d59897d52da1a8f95794e1c211a3b`
