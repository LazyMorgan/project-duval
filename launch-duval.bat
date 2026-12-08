@echo off
setlocal
set "DUVAL_RUNTIME_DIR=%LOCALAPPDATA%\ProjectDuvalRuntime"
set "LARP_CACHE_DIR=%DUVAL_RUNTIME_DIR%\cache"
set "LARP_DATA_DIR=%DUVAL_RUNTIME_DIR%\data"
set "LARP_PIPELINE_CACHE_DIR=%DUVAL_RUNTIME_DIR%\cache\pipelines"
if not defined LARP_CONTROLS_INI if exist "%DUVAL_RUNTIME_DIR%\controls.ini" set "LARP_CONTROLS_INI=%DUVAL_RUNTIME_DIR%\controls.ini"
rem For a separate game install, set LARP_GAME_DIR to its directory before launch.
set "DUVAL_EXE=%~dp0larp.exe"
if not exist "%DUVAL_EXE%" set "DUVAL_EXE=%~dp0target\release\larp.exe"
set "DUVAL_GAME_EXE=%~dp0game_scarlett_master.exe"
if defined LARP_GAME_DIR set "DUVAL_GAME_EXE=%LARP_GAME_DIR%\game_scarlett_master.exe"
if not exist "%DUVAL_EXE%" (
  echo larp.exe missing. Install the runtime or build the checkout.
  pause
  exit /b 1
)
if not exist "%DUVAL_GAME_EXE%" (
  echo Game executable missing. Set LARP_GAME_DIR to the game folder.
  pause
  exit /b 1
)
set "LARP_PROMPTS=auto"
set "LARP_SHADER_REPLACE=%DUVAL_RUNTIME_DIR%\shader-replace"
set "LARP_FRAME_RATE=60"
set "LARP_RT_PERF_PATCH=1"
set "LARP_RT=1"
set "LARP_PIPELINE_WAIT_MS=8"
set "LARP_KEPT_MIPS_MB=512"
set "LARP_DS_TRIGGERS=1"
set "LARP_DLSS_PATH=%DUVAL_RUNTIME_DIR%\upscalers\dlss"
set "LARP_FSR_PATH=%DUVAL_RUNTIME_DIR%\upscalers\fsr"
set "LARP_RESOLUTION=1920x1080"
set "LARP_COPY_MEMO=1"
set "LARP_TEXTURE_AT_CACHE=1"
set "LARP_TRAINER=1"
set "LARP_DEVTOOLS=1"
set "LARP_PRELOAD_THREADS=high"
set "LARP_DSTORAGE_WORKERS=8"
set "LARP_DSTORAGE_STAGING_MB=128"
if not exist "%DUVAL_RUNTIME_DIR%" mkdir "%DUVAL_RUNTIME_DIR%"
if not exist "%LARP_CACHE_DIR%" mkdir "%LARP_CACHE_DIR%"
if not exist "%LARP_DATA_DIR%" mkdir "%LARP_DATA_DIR%"
if not exist "%DUVAL_RUNTIME_DIR%\logs" mkdir "%DUVAL_RUNTIME_DIR%\logs"
cd /d "%DUVAL_RUNTIME_DIR%" || exit /b 1
"%DUVAL_EXE%" run "%DUVAL_GAME_EXE%" --execute --card-budget 5600 -- -Preload > "%DUVAL_RUNTIME_DIR%\logs\play.log" 2>&1
set "EXITCODE=%ERRORLEVEL%"
type "%DUVAL_RUNTIME_DIR%\logs\play.log"
if not "%EXITCODE%"=="0" pause
exit /b %EXITCODE%
