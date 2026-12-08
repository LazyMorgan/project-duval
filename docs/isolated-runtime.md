# Isolated RTX 5060 profile

The Windows launcher keeps writable files under %LOCALAPPDATA%\ProjectDuvalRuntime. Set LARP_GAME_DIR to the directory containing your own title executable if the game is installed separately. The launcher looks for larp.exe next to itself, then in target\release.

Place your compiled shader overrides in shader-replace under the runtime folder. Optional DLSS and FSR libraries go in upscalers\dlss and upscalers\fsr. The runtime reads controls.ini from this folder when present. Saves and settings live under data, separate from the cache. To set up the static Desktop icon, run create-duval-shortcut.ps1 with the supplied icon alongside the launcher.

The RTX 5060 profile enables hardware ray tracing and sets --card-budget 5600, LARP_KEPT_MIPS_MB=512 and LARP_PIPELINE_WAIT_MS=8. The wait setting bounds the first wait for eligible graphics pipelines. A later draw can still wait for the pipeline to finish. Reuse the matching local pipeline cache to reduce first-use hitches. A fresh installation builds its own cache. The release ships no game files, compiled overrides, driver blobs, upscaler DLLs or saves.
