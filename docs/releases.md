# Project Duval Releases

Download `Project-Duval-Windows-x64.zip` from the [Project Duval GitHub Releases](https://github.com/LazyMorgan/project-duval/releases). It is a small Windows x64 runtime package for an existing, complete game folder.

## Included files

The archive contains `larp.exe`, `launch-duval.bat`, `create-duval-shortcut.ps1`, `Grand Theft LOGO.png`, `Grand Theft LOGO.ico`, `controls.ini`, `scripts\duval_devtools.lua`, `README.md`, and `LICENSE`.

It does not include the game executable, proprietary game archives, saves, or shader replacement assets. Extract the archive into an existing game folder beside `game_scarlett_master.exe`. Keep the runtime executable named `larp.exe`.

## Verifying the archive

Each GitHub release lists the archive's SHA-256. Verify it in PowerShell with:

```powershell
Get-FileHash .\Project-Duval-Windows-x64.zip -Algorithm SHA256
```

## Updating

Back up user data before replacing runtime files. Preserve your game folder, saves, shader replacement assets, and pipeline cache. Replace only the Project Duval runtime package files when updating.