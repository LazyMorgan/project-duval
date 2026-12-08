@echo off
setlocal
set "LARP_PROMPTS=auto"
set "LARP_SHADER_REPLACE=%~dp0shaders\replace"
set "LARP_CACHE_DIR=%~dp0cache"
set "LARP_DATA_DIR=%~dp0data"
set "LARP_FRAME_RATE=60"
set "LARP_RT_PERF_PATCH=1"
set "LARP_DS_TRIGGERS=1"
set "LARP_DLSS_PATH=%~dp0larp-runtime\dlss"
set "LARP_FSR_PATH=%~dp0larp-runtime\fsr"
set "LARP_RESOLUTION=1920x1080"
set "LARP_COPY_MEMO=1"
set "LARP_TEXTURE_AT_CACHE=1"
set "LARP_TRAINER=1"
set "LARP_DEVTOOLS=1"
set "LARP_PRELOAD_THREADS=high"
set "LARP_DSTORAGE_WORKERS=8"
set "LARP_DSTORAGE_STAGING_MB=128"
cd /d "%~dp0"
if exist "%~dp0create-duval-shortcut.ps1" powershell.exe -NoProfile -NonInteractive -WindowStyle Hidden -ExecutionPolicy Bypass -File "%~dp0create-duval-shortcut.ps1" -IconPath "%~dp0GTA_VI_256x256.ico" >nul 2>&1
if not exist "%~dp0logs" mkdir "%~dp0logs"
"%~dp0larp.exe" run "%~dp0game_scarlett_master.exe" --execute --card-budget 6000 -- -Preload > "%~dp0logs\play.log" 2>&1
set "EXITCODE=%ERRORLEVEL%"
type "%~dp0logs\play.log"
if not "%EXITCODE%"=="0" (
  echo Launcher exited with code %EXITCODE%. Review the log above.
  pause
)
exit /b %EXITCODE%
