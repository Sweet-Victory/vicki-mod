# The Vicky Mod — Alpha

Written 2026-12-03.

**Works with:** Darner **v2026.12.02.02** only, and the Xbox version of the game, 1.0.2.1.
This version of the mod does not work with any other Darner version.

![Vicky in a story scene, in one of her own outfits](images/vicky-apartment.jpg)

## What it is

The Vicky Mod lets you play the whole game as Vicky (the game's files spell her name
"Vicki") in place of Lucia. She is there in free roam, in missions and in story scenes, with
her own face, freckles, tattoos, hair and her own outfits. You switch between her outfits at
any time from the F1 menu.

It is built into **Darner v2026.12.02.02**, the open-source program that runs the Xbox
version of the game (1.0.2.1) on a PC. It is not a file you drop next to the game, and it
contains no game files.

## What works in the alpha

- **Vicky everywhere Lucia would be.** Free roam, missions, cutscenes and scripted scenes
  such as the prison scene.
- **Fifteen looks, switched from the F1 menu** (the item "VICKI LOOK", 0 to 14). Looks 0 to
  13 are her own outfits from the game. Look 14 is her plain skin with nothing on.
- **Her own body and face on every look:** freckles, tattoos, eye colour, lashes, nails,
  piercings, and her black hair with the coloured fringe.
- **No flicker.** Earlier versions made her flash to a low-detail model on their own, in
  some situations many times a second (after a car crash, after throwing a grenade). That
  is fixed. A short flash when you change her outfit yourself is normal; the game does
  the same for Lucia.
- **Your game files are never changed.** Everything happens in memory while the game runs.
  Take the mod away and the game is exactly as it was.
- **The saves are copied to a backup folder at every start.**

## Screenshots

All taken in the alpha, in the game's own story scenes and gameplay.

| | |
|---|---|
| ![The prison scene, from behind: her buns, choker and back tattoos](images/vicky-prison-window.jpg) | ![Gameplay in the prison cell](images/vicky-prison-cell.jpg) |
| The prison scene | Gameplay in the same scene |
| ![A cutscene on the beach at sunset](images/vicky-beach-sunset.jpg) | ![A close-up in a car at night](images/vicky-car-night.jpg) |
| A cutscene on the beach | A close-up at night |

## Install

1. Download `VickyMod-alpha1.zip` from the Releases page and unzip it.
2. Copy these three files into the folder of **your own copy** of the game, next to
   `game_scarlett_master.exe`:
   - `darner-vicky.exe`
   - `Play-Vicky.cmd`
   - `vicky-rules.txt`
3. Double-click `Play-Vicky.cmd`. Windows may say the publisher is unknown, because the
   program is not signed: "More info", then "Run anyway".
4. In the game, press **F1**, go to the **ADVANCED** page and change **VICKI LOOK** to switch
   her outfit. She starts in look 0, her own default outfit.

**To remove it,** delete those three files. Nothing else was changed.

**If you already use Darner:** your own `darner.exe` stays as it is. The mod's program has
its own name and sits beside it.

## Why the alpha is this version

There is a more ambitious version of this mod on our bench (see "Progress beyond the alpha"
below). We are releasing this one first for one reason: **it is the state in which
everything works with the story.**

- In the alpha, every time the game dresses Lucia, for any reason, she gets the Vicky look
  you chose in F1. There are no exceptions, so there is nothing a story scene can do to
  bring Lucia back. That is why it is stable.
- The price of that simplicity is that the game's own wardrobe, barber and makeup cannot
  change her. In the alpha, F1 is the only way to change how she looks.
- The more ambitious version makes the wardrobe, haircuts and makeup work on her, but it is
  not yet reliable in story scenes. We would rather release something smaller that never
  breaks than something bigger that breaks in the middle of the story.

## How it works

### In plain words

The game still believes you are playing Lucia. Her story, her saves, her animations and her
voice are all untouched. The mod only changes one thing: what she looks like. Whenever the
game is about to put an outfit on Lucia, the mod hands it one of Vicky's outfits instead.

Vicky is a character who already exists in the game, with a complete set of her own
outfits. The mod does not add a model or textures. It uses what is already in your copy of
the game.

### In more detail

- **The swap.** The game has a routine that dresses a character in an "appearance" (a
  small record naming one look out of a character's wardrobe) and another that builds a
  character already dressed. The mod watches both. When the character is Lucia, it replaces
  the appearance with one from Vicky's wardrobe, picked by the F1 setting, after making sure
  the game has loaded the files that look needs.
- **Why there is no flicker.** In some situations the game asks to dress her again and
  again, sometimes many times a second, sometimes with a different one of Lucia's outfits
  each time. Every such request used to rebuild her, and a low-detail stand-in showed for
  a moment. The mod now leaves out any request that would only put on the look she is
  already wearing. A change of look from F1 still goes through.
- **The plain skin (look 14).** None of Vicky's own looks is her body with nothing on, so
  one was made from her last look by switching its clothes off. This is done with a small
  rules file that changes a few bytes of the game's data as it is read into memory. Nothing
  on disk changes.
- **The lipstick.** Six of her looks carry a lipstick layer (2, 6, 11, 12,
  13 and 14). On the player it draws broken, with a pale blocky patch on the upper lip. The
  alpha switches that one layer off with the same kind of rule, so her lips are clean and
  bare on every look. Her other nine looks never had it.
- **A log.** Every time the game dresses her, a line goes into a log file with the time and
  what was asked for. This is how the flicker and every other problem so far was found.

## Progress beyond the alpha

This is real, tested progress. It is not in the alpha because of what happens in story
scenes.

### What we got working

In a separate trial build, the outfits the game itself puts together for Lucia are let
through onto Vicky instead of being replaced. The game builds those outfits on top of what
she is already wearing, so she stays Vicky and gets Lucia's clothes. With that:

- **The wardrobe works.** Clothes saved on a save game and clothes picked in the game's
  wardrobe appear on Vicky.
- **Every haircut at the barber works,** and each one keeps her own black and coloured
  hair colouring.
- **Makeup works,** with slight roughness at the edge of the lips.
- **She loads into a save standing in the proper pose,** as Lucia does.
- We also learned that any single piece of Lucia's clothing can be put on a Vicky look
  directly, which is the basis for mixing the two wardrobes later.

Clothes shops are expected to work the same way but have not been tested.

### What goes wrong in story scenes

- In some cutscenes the game lays its own pieces over her: one of Lucia's hairstyles, and
  skin layers that cover Vicky's freckles until the scene ends.
- A few scenes, the prison scene among them, build a look from nothing with Lucia's own
  body in it. Let through, that look turns her into Lucia on the spot.
- Our first attempt to catch those looks and rebuild them as "Vicky plus the scene's
  clothes" crashed the game in the prison scene. The rebuilt look needs its files loaded,
  and the way we asked for that is not allowed at that moment.

None of this affects the alpha, because the alpha does not contain any of that code.

## Known issues in the alpha

- **The game's wardrobe, barber, makeup and clothes shops do not change her.** Use F1.
- **No lipstick** on any look, because the lipstick layer drew broken.
- **A look change from F1 can take a moment** in heavily scripted scenes. It lands when the
  game next dresses her.
- **Skin detail can come out differently from one outfit switch to the next.** If a colour
  is missing on her body after a switch, switch to another look and back.
- **She keeps Lucia's voice.**
- **Saves: use a separate slot.** What a save made while playing as Vicky looks like in
  the unmodded game has not been checked for the alpha. A save made in the trial build
  with wardrobe clothes on her did not look right without the mod.

## Future plans

This alpha is the first release, not the last. Development continues, and future releases
will build on it. In the order we expect to do them:

1. **Red lipstick, drawn properly.** An older screenshot shows the same layer looking
   right, so it can be done.
2. **The wardrobe, haircuts and makeup as a switch in F1.** Off is the alpha as it is
   today. On is the trial behaviour for free roam.
3. **Story scenes that respect how you dressed her.** The idea: remember the look the
   player has made in free roam (clothes, hair, makeup) and put that on her in story
   scenes, in place of the scene's own look. It rebuilds nothing, which avoids the crash
   described above.
4. **Story outfits on Vicky.** The prison outfit and the other outfits the story puts on
   Lucia, worn by Vicky with her own face and hair.
5. **Vicky's own clothes and hairstyles offered inside the game's wardrobe and barber,**
   so F1 is no longer needed to change outfits.
6. **A framework for other characters.** Nothing in the method is specific to Vicky. The
   same approach should work for other characters in place of Lucia, and for Jason.
7. **Newer Darner versions,** once their source is published.
8. **A form that works with a stock Darner program.** Today the mod has to be compiled in.
   The goal is an add-on that attaches to an unmodified `darner.exe`, so installing it
   needs no special build.

## What you need

- Your own copy of the game, Xbox version 1.0.2.1. **The mod includes no game files and
  never will.**
- A PC that runs the game through Darner v2026.12.02.02.
- **This exact Darner version.** The mod is source code built into Darner. It is not an
  add-on, and it will not work with a different Darner program placed beside it.

### Why it works with the source and not with the exe

In technical terms, the Vicky Mod is a **source-level modification** of Darner, not a
patch for a finished program.

- **What it is made of.** Rust code added to Darner's own source tree: a handful of files
  in the `darner-hle`, `darner-loader` and `darner-gpu` crates (the hooks on the game's
  dressing routines, the in-memory data rules, and the F1 menu item), plus a small change
  to the launcher script. These are compiled together with the rest of Darner into one
  `darner.exe`.
- **What that means.** The mod lives inside the program it was compiled into. A stock
  `darner.exe` downloaded from the Darner project does not contain it, and this version has
  no way to add it to one afterwards: there is no plug-in file, no injector and no binary
  patch.
- **Why the version is fixed.** The changes are written against the source of Darner
  v2026.12.02.02 and rely on its internals. They also rely on fixed addresses of routines
  inside the game's own program, version 1.0.2.1. A different Darner version or a different
  game version needs the changes to be carried over and rebuilt.
- **How you get it.** Either use the ready-made build we provide, which is Darner
  v2026.12.02.02 compiled with the mod in it, or build it yourself: take the Darner
  v2026.12.02.02 source, add the mod's source files, and run
  `cargo build --release --locked -p darner`.

## What is in the download

- `darner-vicky.exe`: a ready-made build of Darner v2026.12.02.02 with the mod in it, so
  nothing has to be compiled.
- `Play-Vicky.cmd`: the start script. It switches the mod on and starts the game.
- `vicky-rules.txt`: the small rules file for the plain skin and the lipstick.
- `source`: the mod's changed source files, and the complete source the program was built
  from, as Darner's licence requires.
- `LICENSE` and `CREDITS.md` from Darner.

## Credits and licence

- **Darner** is the work of its author, TrustNo1, and is licensed GPL-3.0-or-later. The
  Vicky Mod is a set of changes to Darner and is released under the same licence, with its
  source.
- The game, its characters and all of its files belong to their owners. This mod contains
  none of them.
