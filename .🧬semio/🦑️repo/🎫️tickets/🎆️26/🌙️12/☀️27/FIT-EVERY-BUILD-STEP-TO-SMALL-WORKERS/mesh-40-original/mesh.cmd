@echo off
set "dir=%~dp0"
set /p runtime=<"%dir%runtime"
if /i "%~1"=="serve" goto serve
"%runtime%" "%dir%mesh.mjs" %*
exit /b
:serve
"%runtime%" "%dir%mesh.mjs" %* >>"%dir%service.log" 2>&1
