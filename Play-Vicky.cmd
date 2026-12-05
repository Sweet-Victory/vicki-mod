@echo off
rem The Vicky Mod, alpha 3.2. For Darner v2026.12.04.01 and the game's Xbox version 1.0.2.1.
rem Put this file, Restore-Lucia.cmd, darner-vicky.exe and vicky-rules.txt into the folder of your
rem own copy of the game, next to game_scarlett_master.exe, and double-click this file.
rem It starts the game through darner-vicky.exe with the mod switched on. Nothing in the game's
rem folder is changed. Before you remove the mod, run Restore-Lucia.cmd once (see the README).
setlocal
set "HERE=%~dp0"
set "GAME="
if exist "%HERE%game_scarlett_master.exe" set "GAME=%HERE%game_scarlett_master.exe"
if not defined GAME if exist "%HERE%gta 6.exe" set "GAME=%HERE%gta 6.exe"
if not defined GAME goto nogame
if not exist "%HERE%darner-vicky.exe" goto nofiles
if not exist "%HERE%vicky-rules.txt" goto nofiles
set "MODE="
set "WHAT=The Vicky Mod, alpha 3.2, Darner v2026.12.04.01. Outfits: F1, ADVANCED, VICKI LOOK."
if /i "%~1"=="restore" set "MODE=--set DARNER_PLAYER_RESTORE=1"
if /i "%~1"=="restore" set "WHAT=The Vicky Mod, RESTORE mode: Lucia gets her own look back. Load your save, SAVE the game, then quit."
echo %WHAT%
"%HERE%darner-vicky.exe" play "%GAME%" --set DARNER_LUCIA_WEARS=cs_vicki %MODE% --set DARNER_PLAYER_MODEL_DEFAULT=off --set DARNER_PLAYER_SWITCH=1 --set DARNER_PLAYER_AUTO=0 --set DARNER_PLAYER_LIKE=off --set DARNER_PLAYER_LEAD=off --set DARNER_PLAYER_MODEL_DETAIL=0 --set "DARNER_DATA_SWAPS=%HERE%vicky-rules.txt" --set "DARNER_PLAYER_MODEL_LOG=%HERE%vicky-mod.log"
set RC=%ERRORLEVEL%
if "%RC%"=="0" exit /b 0
echo.
echo Finished with exit code %RC%.
pause
exit /b %RC%

:nogame
echo The game's exe was not found in "%HERE%".
echo Put Play-Vicky.cmd, Restore-Lucia.cmd, darner-vicky.exe and vicky-rules.txt into the folder
echo of your own copy of the game, next to game_scarlett_master.exe, and start Play-Vicky.cmd there.
pause
exit /b 2

:nofiles
echo darner-vicky.exe or vicky-rules.txt was not found in "%HERE%".
echo All four files of the mod belong together in the game's folder.
pause
exit /b 2
