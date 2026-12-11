@echo off
rem The managed bun entry for Windows: inside a checkout every start runs the Bun that the checkout package.json pins (packageManager), from any directory, because bunfig.toml and its runtime guard are read only in the directory a Bun starts in; outside a checkout it hands over to the next bun on the PATH. The project marker is matched by wildcard so this file stays ASCII.
setlocal EnableDelayedExpansion
set "SELF=%~dp0"
if "%SELF:~-1%"=="\" set "SELF=%SELF:~0,-1%"
set "HERE=%CD%"
if defined SEMIO_WORKSPACE_ROOT set "HERE=%SEMIO_WORKSPACE_ROOT%"
set "ROOT="
for /l %%i in (1,1,32) do if not defined ROOT call :probe
if not defined ROOT goto outside
set "PIN="
for /f "tokens=2 delims=@" %%v in (findstr /c:"packageManager" "!ROOT!\package.json") do set "PIN=%%v"
set "PIN=!PIN:"=!"
set "PIN=!PIN:,=!"
set "FOUND="
for /d %%d in ("!ROOT!\.cache\b\t\m\bun\*") do if not defined FOUND if exist "%%~d\bun.exe" for /f "delims=" %%v in ("%%~d\bun.exe" --version 2^>nul) do if "%%v"=="!PIN!" set "FOUND=%%~d"
if defined FOUND goto pinned
where repo >/dev/null 2>/dev/null || goto missing
endlocal
repo tools exec --light bun -- %*
exit /b
:missing
echo The pinned bun !PIN! is not provisioned and no repo launcher is on the PATH; run the installer under !ROOT!\launcher\install 1>&2
echo Das gepinnte bun !PIN! ist nicht bereitgestellt und kein repo-Starter liegt im PATH 1>&2
exit /b 2
:pinned
set "BUN=!FOUND!\bun.exe"
set "LEAD=!FOUND!"
endlocal & set "PATH=%LEAD%;%PATH%" & "%BUN%" %*
exit /b
:probe
if exist "!HERE!\package.json" if exist "!HERE!\*project.json" findstr /c:"\"workspaces\"" "!HERE!\package.json" >/dev/null 2>/dev/null && set "ROOT=!HERE!"
if not defined ROOT for %%p in ("!HERE!\..") do if /i not "%%~fp"=="!HERE!" set "HERE=%%~fp"
exit /b
:outside
set "REST="
for %%d in ("%PATH:;=";"%") do if /i not "%%~fd"=="%SELF%" set "REST=!REST!;%%~d"
set "PATH=!REST:~1!"
where bun >/dev/null 2>/dev/null || (echo bun was not found on the PATH. 1>&2 & echo bun wurde im PATH nicht gefunden. 1>&2 & exit /b 127)
endlocal & set "PATH=%PATH%"
bun %*
exit /b
