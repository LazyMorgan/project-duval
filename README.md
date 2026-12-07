# Project Duval

Project Duval is a Windows x64 build and runtime profile based on the Larp compatibility layer. This repository contains source and configuration only; provide your own game files and keep proprietary runtime assets out of Git.

## RTX 5060 baseline

The target profile is an RTX 5060 with 8 GB of physical VRAM:

- Launch with `--card-budget 6000` (MiB) to keep the layer's requested card budget near the available DXGI budget.
- Hardware ray tracing is enabled by default on supported hardware and remains controllable with `LARP_RT` and the F10 graphics menu.
- The 6000 MiB setting is a budget target, not a guarantee that every workload stays below the GPU driver's current budget. Check runtime memory telemetry when changing resolution or quality.

## Visual stability work

This baseline collects changes intended to prevent texture and masked-pass flicker:

- Wait for quad-mask pipeline variants instead of drawing a temporary unmasked base pipeline while they compile.
- Keep the earlier mip-cache and upload-arena lifetime policy; avoid the automatic mip ceiling and spare-arena trimming introduced by `e159429`.
- Retain the title's normal stream-budget policy unless a stream budget is explicitly requested, avoiding the automatic one-third budget reduction on smaller cards from `a086408`.
- Include the upstream Wave32 reflection/probe shader corrections.

These are stability fixes for the reported symptoms; complete in-game validation on the target GPU is still needed before calling the result flicker-free.

## Shader and streaming runtime

Keep the precompiled replacement set beside the runtime executable at `shaders/replace/`. The current package contains 170 `.dxil` shaders, 64 `.views` mappings, and 5 `.interface` mappings. These compiled runtime assets and game files are not source-controlled here.

The Windows launcher uses DirectStorage with `LARP_DSTORAGE_WORKERS=8` and `LARP_DSTORAGE_STAGING_MB=128`. It reuses the existing pipeline cache; `LARP_PRELOAD` stays unset for a normal launch. The game arguments include `-Preload` for the title's own content streaming and are separate from Larp's pipeline-cache warm-up mode.

Example launch:

```powershell
.\larp.exe run "C:\path\to\game-folder" --execute --card-budget 6000 -- -Preload
```

## Build

On Windows, install the stable Rust toolchain, Visual Studio C++ Build Tools, and the Windows SDK, then run:

```powershell
cargo +stable build --release -p larp
```

## Upstream and license

Project Duval is based on [Larp](https://github.com/gamingwithhomie/larp), which is based on [VIctory](https://github.com/Marvisak/VIctory) and incorporates work from [Darner](https://github.com/tyr0nsur/Darner). See [`LICENSE`](LICENSE) for the applicable GPL terms and retain upstream notices when redistributing.
