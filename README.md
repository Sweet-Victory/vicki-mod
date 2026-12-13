# The Vicki Mod — Alpha 5.1

Play the whole game as **Vicki** in place of Lucia: her own face, freckles, tattoos, hair and outfits, with Lucia's moves, voice, phone, missions and cutscenes unchanged. Jason stays himself.

Nothing to set up: she is simply Lucia.

![Vicki in a story scene, in one of her own outfits](images/vicky-apartment.jpg)

**Works with:** the Xbox version of the game, **1.0.2.1** only. No game files are included; you need your own copy.

## New in alpha 5.1

- **The prison outfit.** In the opening prison scene Vicki now wears the orange prison clothes, in the cutscene, the mugshot and the cell, with her own face and hair.
- **The flashback from the prison window** (the coffee shop, then the bank) keeps Vicki's own haircut; she wears the scene's clothes.
- Both work with **Wardrobe On** (the default). With an Outfit picked in F5 (Wardrobe Off) she keeps that outfit there instead.

## New in alpha 5.0

- **The game's wardrobe and shops work on Vicki.** In story scenes she wears Lucia's outfits on her own look, and what you pick is kept in your saves.
- **All of her own outfits**, picked in F5.
- **Swap places:** in story scenes the real Vicki is shown as Lucia, so nobody appears twice.
- **A new F5 menu**, just for Vicki.
- **Fixed:** no invisible Vicki or floating clothes after a load, and gear like the stash bag and parachute no longer takes her outfit off.

## Screenshots

All taken in the alpha, in the game's own story scenes and gameplay.

| | |
|---|---|
| ![The prison scene, from behind: her buns, choker and back tattoos](images/vicky-prison-window.jpg) | ![Gameplay in the prison cell](images/vicky-prison-cell.jpg) |
| The prison scene | Gameplay in the same scene |
| ![A cutscene on the beach at sunset](images/vicky-beach-sunset.jpg) | ![A close-up in a car at night](images/vicky-car-night.jpg) |
| A cutscene on the beach | A close-up at night |

## Install

Download `VickiMod-alpha5.1.zip` from the Releases page and **unzip the whole thing**.

**CNF (larp):** copy `for-CNF\winmm.dll` into CNF's `bin` folder, next to `larp.exe`. Start CNF as usual (`series-x.cmd` or `series-s.cmd`).

**Darner (official `darner.exe`):** open `%LOCALAPPDATA%\darner` (paste that into the Explorer address bar), make a folder `mods` in it if there is none, and copy `for-Darner\vicki-mod.dll` into `mods`.

**VODKA:** drag your VODKA folder (the one with `vodka.exe`) onto **`Install for VODKA.cmd`**, or double-click it and paste the folder's path. It puts the mod in VODKA's `mods` folder. By hand: make a folder named `mods` next to `vodka.exe` if there is none, and copy `for-VODKA\vicki-mod.dll` into it.

**Started VODKA from a launcher and can't find `vodka.exe`?** Start the game, open Task Manager (Ctrl+Shift+Esc), right-click **vodka.exe** and choose **Open file location**: that is VODKA's folder. Close the game before installing.

All the files are the same mod; for CNF it has to be named `winmm.dll`.

**Updating from alpha 5.0:** replace the old file; your settings are kept.

**Updating from alpha 4.x:** replace the old file. Your old `vicky-swap.ini` is not read any more; the new settings file is `vicki-mod.ini`.

Do **not** use it together with other mods that change Lucia's look: they change it in the same places.

## How to use it

1. **Start the game and load your save.** Vicki is there at once.
2. **Save the game, then load that save once.** The game's wardrobe only fully works on her after one load.
3. **Dress her**, one of two ways:
   - **Wardrobe On** (F5): use the in-game wardrobe and shops as usual.
   - **Outfit** (F5): one of Vicki's own outfits. Wardrobe then switches itself off.
4. **To keep an outfit, save it at the in-game wardrobe**, then save the game. A hat or glasses put on from the quick menu is dropped by the game itself when you quit.

## The F5 menu

**F5** opens it (Xbox controller: **RB + D-pad Right**). Up/Down choose a row, Left/Right change it, F5 closes it.

- **Outfit:** Vicki's own outfits. Picking one keeps it.
- **Wardrobe:** On, the game's wardrobe and shops dress her; Off, she stays in the outfit above.
- **Swap places:** On, the real Vicki is shown as Lucia in story scenes.
- **Mod:** On, or Off (Lucia as the game has her).

Your choices are kept in `vicki-mod.ini` next to the mod file.

## Good to know

- **Continue loads the autosave.** A manual save made just before quitting is not what Continue opens; pick it under Load Game.
- She is on Lucia's body, so she is Lucia's height.
- Change outfits in free roam, not in the middle of a mission or a cutscene.

## Removing the mod

A save made as Vicki keeps her look as the player's outfit. Before removing the mod: open F5, set **Mod** to Off, save the game, load that save once, save again, quit. Then delete the mod file.

## Known issues

- Story outfits were checked through chapter 3 and in the opening prison scenes. If a story scene shows the wrong outfit or Lucia's hair on Vicki, send `vicki-mod.log` and say which scene: it shows exactly what the game asked for, so it can be added.
- On CNF and VODKA, a **PlayStation controller's** D-pad may still reach the game while the menu is open. Xbox pads and the keyboard are fine.
- In **exclusive fullscreen** the menu may not show; windowed or borderless is fine.
- Tested on CNF and VODKA; on Darner it should work the same, but it has been played less there.

## Reporting a problem

Send `vicki-mod.log` (next to the mod file): it says whether the mod found the game, placed its hooks, and every time it dressed her.

## Licence and source

The mod is GPL-3.0-or-later (see `LICENSE`). The complete source is in `source\`; build it with `cargo build --release` in that folder.

- The hook mechanism is ported from Darner (`callhook`, by TrustNo1 and Darner's contributors).
- Everything else is this mod's own code.
