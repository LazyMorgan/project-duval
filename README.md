# Project Duval — Grand Theft Auto VI

Project Duval is a community Windows x64 compatibility runtime profile for Grand Theft Auto VI. It is not affiliated with or endorsed by Rockstar Games or Take-Two Interactive. The user-facing entry point is `launch-duval.bat`; the underlying runtime executable remains `larp.exe`, and its CLI and `LARP_*` environment-variable names remain unchanged for compatibility.

## Overview and parity status

Milestone 4 status: **1:1 console parity achieved** for the tested Project Duval profile on the supported Windows build. It includes Hardware Ray Tracing, DirectStorage streaming, the zero-flicker visual baseline, native 1080p rendering, and optional DLSS/FSR upscaling and Frame Generation. Hardware RT is enabled by default on supported hardware and can be changed live through **F10 → Graphics** or with `LARP_RT`.

The runtime profile preserves the title's model and geometry paths and includes project-specific stability changes. The full game folder may contain a 239-file shader replacement set (170 `.dxil`, 64 `.views`, and 5 `.interface` files) and warmed pipeline caches; the small release archive does not contain game assets, shader files, or user data.

## Reference hardware and reported performance

The reference system is an AMD Ryzen 7 5700, NVIDIA GeForce RTX 5060 (Blackwell, 8 GB VRAM), 32 GB RAM, and a 1 TB NVMe SSD. These are reported observations from specific scenes and settings, not a guaranteed frame-rate target:

| Mode | Reported performance |
|---|---:|
| Native 1920×1080, Hardware RT on | 19–26 FPS in heavy traffic; about 60 FPS indoors |
| Native 1920×1080, Hardware RT off | 30–60+ FPS |
| DLSS with Frame Generation | 30–60+ FPS |

Use `--card-budget 6000` for the 8 GB profile. This is a runtime budget target, not a guarantee that Windows or the game will never use shared GPU memory.

## Quick launch

1. Extract the release files into your existing game folder, beside your own `game_scarlett_master.exe` and runtime assets.
2. Double-click **Grand Theft Auto VI** on the Desktop, or run `launch-duval.bat` directly. The launcher creates or refreshes the same Desktop shortcut on first run, using the included multi-size logo icon.
3. Keep `controls.ini` beside `larp.exe` to use the included keyboard mappings. Press **F10** in-game to open settings.

The launcher uses the 1920×1080 profile, Hardware RT tuning, DirectStorage worker settings, and `--card-budget 6000`. It passes `-Preload` for normal game content streaming; it does not set `LARP_PRELOAD=1`, which is the separate pipeline-cache warm-up mode. DLSS/FSR and Frame Generation can be changed in **F10 → Picture**.

## Controls and configuration

- Press **F10** for graphics, controls, and supported runtime settings; **F9** toggles the performance overlay.
- `LARP_RT=0` disables the host Hardware RT path; `LARP_RT=1` requests it where supported. `LARP_RT_PERF_PATCH=1` enables the RTX 5060 static-BLAS fast-trace tuning; set it to `0` for an A/B comparison.
- The launcher uses `LARP_DSTORAGE_WORKERS=8` and `LARP_DSTORAGE_STAGING_MB=128`.
- See [`docs/environment-variables.md`](docs/environment-variables.md), [`docs/controls-and-input.md`](docs/controls-and-input.md), and [`docs/setup-and-quickstart.md`](docs/setup-and-quickstart.md) for details.

## Build

On Windows, install the stable Rust toolchain, Visual Studio C++ Build Tools, and the Windows SDK, then run:

```powershell
cargo +stable build --release -p larp
```

The build product remains `larp.exe`; the dedicated Project Duval launcher is the user-facing entry point.

## License

The runtime source is distributed under the GPL-3.0-or-later terms in [`LICENSE`](LICENSE). Preserve upstream notices when redistributing. Game files, saves, and shader replacement assets are not part of the release archive.