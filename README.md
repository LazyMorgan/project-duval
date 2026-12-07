# Project Duval

Project Duval is a Windows x64 compatibility build and runtime profile for the game. The user-facing entry point is the dedicated `launch-duval.bat` launcher; the Desktop shortcut labeled **Duval** is intended to open it when configured for this runtime. The underlying runtime executable remains `larp.exe`, and its CLI and `LARP_*` environment-variable names are unchanged for compatibility.

## Project overview and console-parity status

Milestone 4 status: **1:1 console parity achieved** for the tested Project Duval profile on the supported Windows build. It includes Hardware Ray Tracing, DirectStorage streaming, the zero-flicker visual baseline, native 1080p rendering, and optional DLSS/FSR upscaling and Frame Generation. Hardware RT is enabled by default on supported hardware and can be changed live through **F10 → Graphics** or with `LARP_RT`.

The zero-flicker baseline preserves the title's model and geometry paths and keeps the project-specific stability changes. The runtime package uses a 239-file precompiled shader replacement set (170 `.dxil`, 64 `.views`, and 5 `.interface` files) and a pipeline cache. Keep those assets with the runtime when updating the executable.

## Reference hardware and reported performance

The reference system is an AMD Ryzen 7 5700, NVIDIA GeForce RTX 5060 (Blackwell, 8 GB VRAM), 32 GB RAM, and a 1 TB NVMe SSD. The reported results below are scene- and settings-dependent observations from that system, not a guaranteed frame-rate target:

| Mode | Reported performance |
|---|---:|
| Native 1920×1080, Hardware RT on | 19–26 FPS in heavy traffic; about 60 FPS indoors |
| Native 1920×1080, Hardware RT off | 30–60+ FPS |
| DLSS with Frame Generation | 30–60+ FPS |

Use `--card-budget 6000` for the 8 GB profile. This is a runtime budget target, not a guarantee that Windows or the game will never use shared GPU memory. Check the runtime log when changing settings or comparing scenes.

## Quick launch

For the configured game package, run `launch-duval.bat` from the game folder or use the Desktop shortcut **Duval** when it is configured for this runtime. The launcher keeps the 1920×1080 profile, Hardware RT tuning, DirectStorage worker settings, and `--card-budget 6000`. It passes `-Preload` to the title for normal game content streaming; it does not set `LARP_PRELOAD=1`, which is the separate pipeline-cache warm-up mode.

For a direct command-line launch, use the runtime executable and point it at your own game folder:

```powershell
.\larp.exe run "C:\path\to\game-folder" --execute --card-budget 6000 -- -Preload
```

## Controls and configuration

- Press **F10** in-game to open graphics settings and change Hardware RT, upscaling, Frame Generation, and other supported options live.
- `LARP_RT=0` disables the host Hardware RT path; `LARP_RT=1` requests it where supported. `LARP_RT_PERF_PATCH=1` enables the RTX 5060 static-BLAS fast-trace tuning; set it to `0` for an A/B comparison.
- The launcher uses `LARP_DSTORAGE_WORKERS=8` and `LARP_DSTORAGE_STAGING_MB=128`. It keeps `LARP_UPSCALER=off`, `LARP_UPSCALER_SCALE=1.0`, `LARP_FRAME_GENERATION=off`, and `LARP_RESOLUTION=1920x1080` for the native baseline. Change those values only when intentionally testing an upscaled or generated-frame profile.
- Runtime cache and title settings are kept beside the game package. Back up user saves before changing package layout. Do not delete the pipeline cache when you want to retain warmed pipelines.
- See [`docs/environment-variables.md`](docs/environment-variables.md), [`docs/controls-and-input.md`](docs/controls-and-input.md), and [`docs/setup-and-quickstart.md`](docs/setup-and-quickstart.md) for the detailed references. Technical executable, CLI, and environment-variable names retain their upstream spellings.

## Build

On Windows, install the stable Rust toolchain, Visual Studio C++ Build Tools, and the Windows SDK, then run:

```powershell
cargo +stable build --release -p larp
```

The build product is still named `larp.exe`; the dedicated Project Duval launcher is the user-facing entry point for the configured runtime package.

## Upstream and license

Project Duval retains the upstream Larp compatibility code and its notices. See [`LICENSE`](LICENSE) for the applicable GPL terms; preserve upstream attribution and license notices when redistributing.
