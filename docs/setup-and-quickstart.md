# Project Duval Setup and Quick Start

Project Duval is a community compatibility runtime profile for Grand Theft Auto VI. It is not affiliated with Rockstar Games or Take-Two Interactive. The runtime executable remains `larp.exe`; use the dedicated `launch-duval.bat` launcher.

## Package contents and prerequisites

The `Project-Duval-Windows-x64.zip` release contains `larp.exe`, `launch-duval.bat`, `create-duval-shortcut.ps1`, `Grand Theft LOGO.png`, `Grand Theft LOGO.ico`, `controls.ini`, `scripts\duval_devtools.lua`, `README.md`, and the GPL `LICENSE`. It does not contain the game executable, proprietary game archives, saves, or shader replacement files. You must already have your own complete game folder and runtime assets needed for your installation.

Extract the release contents into the game folder beside your own `game_scarlett_master.exe`. Keep the runtime executable named `larp.exe`; the launcher, hooks, and driver profile expect that filename. Double-click `launch-duval.bat`, or use the Desktop shortcut named **Grand Theft Auto VI**. On its first run, the launcher creates or refreshes that shortcut using the included logo.

## Settings and controls

The launcher runs with `--card-budget 6000`, Hardware RT tuning, and DirectStorage worker settings. It passes `-Preload` for normal game streaming; it does not enable the separate pipeline warm-up mode `LARP_PRELOAD=1`.

`controls.ini` is read beside the executable/package root. It maps keyboard actions and preserves the stock mouse sensitivity/inversion values. Use **F10 → Controls** to view or edit supported input options. Use **F10 → Picture** to change resolution, upscaling, and Frame Generation. **F9** toggles the performance overlay.

For 8 GB GPUs, the provided profile uses a 6000 MB card budget. Performance varies by scene, driver, and settings. Hardware Ray Tracing can be toggled through F10 or `LARP_RT` where supported.

## Troubleshooting

- Check `logs\play.log` beside the package for startup and runtime details.
- Keep existing pipeline caches and user data when updating; back them up before changing package layout.
- If the runtime cannot find a game executable, confirm `game_scarlett_master.exe` is beside `larp.exe` and `launch-duval.bat`.
- See [`controls-and-input.md`](controls-and-input.md), [`environment-variables.md`](environment-variables.md), and [`troubleshooting-and-crashes.md`](troubleshooting-and-crashes.md) for technical details.

## License and game files

Runtime source is GPL-3.0-or-later; see [`../LICENSE`](../LICENSE). The release excludes game content, user saves, and shader replacement assets. Provide your own game files through your licensed installation.