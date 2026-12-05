# The Vicky Mod — Alpha 4.0

Play the whole game as **Vicky** (the game's files spell her name "Vicki") in place of Lucia: her own face, freckles, tattoos, hair and outfits, with Lucia's moves, phone, missions and cutscenes unchanged.

Alpha 4.0 is the first version of the mod as **one file you drop in**. It is not a custom Darner build any more: it works with the **official Darner** (tested with v2026.12.04.01) and with **CNL** (larp).

![Vicky in a story scene, in one of her own outfits](images/vicky-apartment.jpg)

**Works with:** the Xbox version of the game, **1.0.2.1** only. No game files are included; you need your own copy.

## Screenshots

All taken in the alpha, in the game's own story scenes and gameplay.

| | |
|---|---|
| ![The prison scene, from behind: her buns, choker and back tattoos](images/vicky-prison-window.jpg) | ![Gameplay in the prison cell](images/vicky-prison-cell.jpg) |
| The prison scene | Gameplay in the same scene |
| ![A cutscene on the beach at sunset](images/vicky-beach-sunset.jpg) | ![A close-up in a car at night](images/vicky-car-night.jpg) |
| A cutscene on the beach | A close-up at night |


## Install

Download `VickyMod-alpha4.0.zip` from the Releases page and unzip it.

**Darner (official `darner.exe`):**
1. Open `%LOCALAPPDATA%\darner` (paste that into the Explorer address bar). Make a folder `mods` in it if there is none.
   (If you start Darner with your own `DARNER_HOME`, the `mods` folder goes in that folder instead.)
2. Copy `for-Darner\vicky-swap.dll` into `mods`.
3. Start Darner as usual.

**CNL (larp):**
1. Copy `for-CNL\winmm.dll` into CNL's `bin` folder, next to `larp.exe`.
2. Start CNL as usual (`series-x.cmd` or `series-s.cmd`).

Both files are the same mod; for CNL it has to be named `winmm.dll`.

Do **not** use it together with the old Vicky Mod build (`darner-vicky.exe` / `Play-Vicky.cmd`), or together with Menyoo's "Wear Appearance Mode": both change her look in the same places.

## In the game: F5

**F5** opens the mod's menu (Xbox controller: **RB + D-pad Right**). Up/Down choose a row, Left/Right (or Enter / A) change it, F5 closes it.

- **Vicky mod**: ON (Vicky) or OFF (Lucia as the game has her), switched at once.
- **Look**: Vicky's outfits 0 to 14.
- **Wardrobe**: OFF (always the look above), AUTO, or ON (the game's wardrobe, barber, makeup and shops on her).

Your choices are kept in `vicky-swap.ini` next to the mod file and apply again at the next start. While the menu is open the game does not see those keys.

## Removing the mod

A save made as Vicky keeps her body as the player's outfit. Before removing the mod: open the menu, set **Vicky mod** to OFF, **save the game**, quit. Then delete the mod file.

## Known issues

- **Look 14 is her normal look 14.** The plain skin of the old build is not in this version; it is coming back as its own **look 15**.
- **Her own lipstick draws broken** on looks 2, 6, 11, 12 and 13 (the old build switched that layer off; this version does not yet). Wardrobe AUTO with the game's own makeup avoids it.
- On CNL, a **PlayStation controller's** D-pad still reaches the game while the menu is open (CNL reads those pads its own way). Xbox pads and the keyboard are fine.
- In **exclusive fullscreen** the menu may not show; windowed or borderless is fine.
- Some players saw Vicky turn invisible or back into Lucia after the game's wardrobe; still being looked into.

## Reporting a problem

Send `vicky-swap.log` (next to the mod file): it says whether the mod found the game, placed its hooks, and every time it dressed her.

## Licence and source

The mod is GPL-3.0-or-later (see `LICENSE`). It contains code ported from Darner (the hook mechanism, `callhook`, by TrustNo1 and Darner's contributors) and the Vicky Mod's own code. The complete source is in `source\`; build it with `cargo build --release` in that folder.
## Older versions

Alpha 3.2 and earlier were a custom Darner build (`darner-vicky.exe` with `Play-Vicky.cmd`). They stay on the Releases page; alpha 4.0 replaces them.
