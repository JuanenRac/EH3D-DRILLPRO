@echo off
rem Runs DRILLPRO. Builds it first if needed. Extra arguments are passed on:
rem   run.bat [FILE] [--lang en^|es^|it^|de^|fr^|pt^|zh^|ja] [--data DIR]
cd /d "%~dp0"
if not exist "target\release\drillpro.exe" (
    set NOPAUSE=1
    call "%~dp0build.bat"
    set NOPAUSE=
)
if not exist "target\release\drillpro.exe" (
    echo drillpro.exe was not built.
    goto :end
)
rem The data folder of the runs is a copy of config\ made the first time: change it freely, it is not part of the repository.
set DATA_ARGS=--data "%~dp0run-data"
for %%A in (%*) do if /i "%%A"=="--data" set DATA_ARGS=
if not defined DATA_ARGS goto :start
if not exist "%~dp0run-data" mkdir "%~dp0run-data"
for %%F in (DRILLPRO.DCF DRILLPRO.DTD) do if not exist "%~dp0run-data\%%F" copy "%~dp0config\%%F" "%~dp0run-data\%%F" >nul
:start
"target\release\drillpro.exe" %DATA_ARGS% %*
:end
if not defined NOPAUSE pause
