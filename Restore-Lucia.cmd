@echo off
rem The Vicky Mod, alpha 3.2: hands a save back to Lucia before you remove the mod.
rem A save made while playing as Vicky keeps her head and body as the player's outfit; without the
rem mod the game cannot get those for Lucia, and she is drawn with no head or body.
rem This starts the game in restore mode: nothing is dressed as Vicky, and Lucia gets her own
rem default look back. Load your save, SAVE the game, quit. Then the mod's files can be deleted.
if not exist "%~dp0Play-Vicky.cmd" (
  echo Play-Vicky.cmd was not found beside this file. All four files of the mod belong together.
  pause
  exit /b 2
)
call "%~dp0Play-Vicky.cmd" restore
