# The Vicky Mod — Alpha 3.2

Written 2026-12-05.

**Works with:** Darner **v2026.12.04.01** only, and the Xbox version of the game, 1.0.2.1.
This version of the mod does not work with any other Darner version.

![Vicky in a story scene, in one of her own outfits](images/vicky-apartment.jpg)

## What changed in alpha 3.2

**Alpha 3.2 is alpha 3.1 on the newest Darner, v2026.12.04.01.** The mod itself is unchanged. Replace `darner-vicky.exe` and `Play-Vicky.cmd` with the ones from this zip (the other files are the same). Your saves and F1 settings carry over.

- **Everything new in Darner v2026.12.04.01:** an F1 ASPECT RATIO row (16:9, 16:10, 21:9, 32:9, 4:3), DualSense adaptive triggers, haptics and light bar, a new F1 SCREEN EFFECTS page (vignette, lens flare, depth of field and more), the F1 menu with the mouse, and fixes for ray-tracing "device hung" crashes.
- **The shader cache is rebuilt** by this Darner version: expect stutter during the first runs, or use PRELOAD SHADERS in F1 first.
- VICKI LOOK, VICKI WARDROBE and VICKY MOD are still on the ADVANCED tab.
## What changed in alpha 3.1

**Alpha 3.1 was a fix for alpha 3** (included in alpha 3.2).

- **Fixed: New Game never loading.** Choosing New Game from the pause menu inside a loaded save could cycle loading screens forever. The mod leaves out an outfit request that exactly repeats the last one, which is what stops the flicker after explosions; it had no time limit, so it also left out the request the game makes for a new game minutes later. Now only repeats that come within a second of each other are left out. Thanks to grassfinn for the report, the log and the testing.

## What changed in alpha 3

If you have alpha 1 or alpha 2, replace the mod's files in your game folder with the ones
from alpha 3. **Alpha 1 should not be used any more:** it could get stuck on loading screens.

- **Updated to Darner v2026.12.03.02.** That Darner version brings its own fixes, among
  them crashes at the start on AMD cards, and a new F1 menu with tabs. The mod's two rows,
  VICKI LOOK and VICKI WARDROBE, are on the ADVANCED tab.
- **Fixed: Lucia invisible after removing the mod.** A save made while playing as Vicky,
  loaded without the mod, showed Lucia's clothes, hair and teeth with no head or body. A new
  switch in the F1 menu, **VICKY MOD**, turns her back into Lucia on the spot, so a save
  can be handed back to Lucia before the mod is removed. See "Removing the mod" below.
  Thanks to yellowar1 and grassfinn for the reports and screenshots.
- **The wardrobe works on every look, not only look 14.** The game's clothes go on top of
  whatever VICKI LOOK she is in. Look 14, her plain skin, is the clean base if you want only
  the wardrobe's clothes to show.
- **Still here from alpha 2:** the VICKI WARDROBE switch (the game's wardrobe, haircuts and
  makeup on Vicky) and the fix for getting stuck on a loading screen.
- **Not yet:** Vicky's own outfits and hairstyles are not offered inside the game's
  wardrobe or barber. Her own looks are still chosen from F1.

## What it is

The Vicky Mod lets you play the whole game as Vicky (the game's files spell her name
"Vicki") in place of Lucia. She is there in free roam, in missions and in story scenes, with
her own face, freckles, tattoos, hair and her own outfits. You switch between her outfits at
any time from the F1 menu.

It is built into **Darner v2026.12.04.01**, the open-source program that runs the Xbox
version of the game (1.0.2.1) on a PC. It is not a file you drop next to the game, and it
contains no game files.

## What works in the alpha

- **Vicky everywhere Lucia would be.** Free roam, missions, cutscenes and scripted scenes
  such as the prison scene.
- **Fifteen looks, switched from the F1 menu** (the item "VICKI LOOK", 0 to 14). Looks 0 to
  13 are her own outfits from the game. Look 14 is her plain skin with nothing on.
- **Her own body and face on every look:** freckles, tattoos, eye colour, lashes, nails,
  piercings, and her black hair with the coloured fringe.
- **No nonstop flicker.** An early version made her flicker many times a second to a
  low-detail model in some situations (after a car crash, after throwing a grenade). That
  is fixed. A single brief flash can still happen now and then when the game re-dresses
  her, and a short flash when you change her outfit yourself is normal.
- **Your game files are never changed.** Everything happens in memory while the game runs.
  Saves made while playing as Vicky do remember her; see "Removing the mod".
- **The saves are copied to a backup folder at every start.**

## Screenshots

All taken in the alpha, in the game's own story scenes and gameplay.

| | |
|---|---|
| ![The prison scene, from behind: her buns, choker and back tattoos](images/vicky-prison-window.jpg) | ![Gameplay in the prison cell](images/vicky-prison-cell.jpg) |
| The prison scene | Gameplay in the same scene |
| ![A cutscene on the beach at sunset](images/vicky-beach-sunset.jpg) | ![A close-up in a car at night](images/vicky-car-night.jpg) |
| A cutscene on the beach | A close-up at night |

## The wardrobe switch (experimental)

F1, ADVANCED tab, **VICKI WARDROBE**, right under VICKI LOOK. It applies while you play.

| Position | Free roam | Story scenes |
|---|---|---|
| **OFF** (default) | Only F1 changes how she looks | Always Vicky, in the look you chose in F1 |
| **AUTO** | The game's wardrobe, barber, makeup and shops change her | A scene that tries to build Lucia from scratch gets your F1 look instead |
| **ON** | The same as AUTO | No check: a scene can show Lucia |

**F1 picks what she is underneath, and the game's wardrobe dresses on top of that.** This
works on every look. Look 14 is her plain skin, so on it only the wardrobe's clothes show.
On her other looks (0 to 13) the wardrobe's clothes are added to that look's own clothes,
which can clash or clip.

What to expect:

- **Haircuts keep her own colouring,** black with the coloured fringe.
- **Her own outfits and hairstyles are not in the game's wardrobe or barber yet.** To wear
  one of her own looks, pick it in F1.
- **AUTO does not catch everything in story scenes.** A scene can still add one of Lucia's
  hairstyles or cover her freckles for its length. If that bothers you, set the switch to
  OFF for story scenes.
- **This part is new and has had far less play time than the rest.** Please report what
  you find.

## Install

1. Download `VickyMod-alpha3.2.zip` from the Releases page and unzip it.
2. Copy these four files into the folder of **your own copy** of the game, next to the
   game's exe (`game_scarlett_master.exe`; a copy named `gta 6.exe` is found too):
   - `darner-vicky.exe`
   - `Play-Vicky.cmd`
   - `Restore-Lucia.cmd`
   - `vicky-rules.txt`
3. Double-click `Play-Vicky.cmd`, from the game folder, not from the unzipped folder.
   Windows may say the publisher is unknown, because the program is not signed: "More
   info", then "Run anyway".
4. In the game, press **F1**, go to the **ADVANCED** tab and change **VICKI LOOK** to switch
   her outfit. She starts in look 0, her own default outfit.

**If you already use Darner:** your own `darner.exe` stays as it is. The mod's program has
its own name and sits beside it. Starting the game with your own Darner does not load the
mod.

## Removing the mod

The game keeps the player's outfit in the save as the list of pieces she is wearing. While
you play as Vicky those pieces include her head and body, and without the mod the game
cannot get them for Lucia. So do this before you go back to playing without the mod:

1. In the game, press **F1**, go to the **ADVANCED** tab and set **VICKY MOD** to **OFF: PLAY
   AS LUCIA**. When the menu closes she turns back into Lucia on the spot, in her default
   clothes.
2. **Save the game,** then quit.
3. Delete the four files. From then on, use the save you just made.

The switch stays where you put it. Set VICKY MOD back to ON to play as Vicky again.

**If you already removed the mod and Lucia is invisible:** put the four files back and
double-click `Restore-Lucia.cmd`. It starts the game with the switch already off. Load your
save, save the game again, and quit. Saves from before you installed the mod were never
affected.

## Why the alpha is this version

There is a more ambitious version of this mod on our bench (see "Progress beyond the alpha"
below). We are releasing this one first for one reason: **it is the state in which
everything works with the story.**

- In the alpha, every time the game dresses Lucia, for any reason, she gets the Vicky look
  you chose in F1. There are no exceptions, so there is nothing a story scene can do to
  bring Lucia back. That is why it is stable.
- The price of that simplicity is that, by default, the game's own wardrobe, barber and
  makeup cannot change her, and F1 is the only way to change how she looks.
- Since alpha 2 the wardrobe, haircuts and makeup are there as a switch that is **off by
  default**.
  They are not yet fully reliable in story scenes, so the stable behaviour stays the
  default and the new part is yours to turn on.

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
- **Why there is no nonstop flicker.** In some situations the game asks for the very same
  appearance again and again, many times a second. Each repeat used to rebuild her, and a
  low-detail stand-in showed each time. The mod leaves out a request that exactly repeats
  the one just made, and since alpha 3.1 only when it comes within a second of it. Alpha 1 went further and also left out different requests that would
  end in the look she already wears; that could leave the game waiting on a loading
  screen, so alpha 2 took it out again.
- **The plain skin (look 14).** None of Vicky's own looks is her body with nothing on, so
  one was made from her last look by switching its clothes off. This is done with a small
  rules file that changes a few bytes of the game's data as it is read into memory. Nothing
  on disk changes.
- **The lipstick.** Six of her looks carry a lipstick layer (2, 6, 11, 12,
  13 and 14). On the player it draws broken, with a pale blocky patch on the upper lip. The
  alpha switches that one layer off with the same kind of rule, so her lips are clean and
  bare on every look. Her other nine looks never had it.
- **What a save keeps, and restore mode.** The game writes the pieces the player wears into
  the save. Played as Vicky, that list holds her head, eyes and body. Loaded without the
  mod, those pieces cannot be had for Lucia and only her own pieces are drawn. With VICKY
  MOD off, the mod dresses nothing as Vicky; it asks the game to put Lucia's own default
  look on her, and when the save's outfit holds none of Lucia's own body it puts that look
  in its place. The next save is hers again.
- **A log.** Every time the game dresses her, a line goes into a log file with the time and
  what was asked for. This is how the flicker and every other problem so far was found.

## Progress beyond the alpha

The first part of this has been in the mod since alpha 2, as the VICKI WARDROBE switch. It
is off by default because of what happens in story scenes.

### What we got working

With the switch on, the outfits the game itself puts together for Lucia are let through
onto Vicky instead of being replaced. The game builds those outfits on top of what
she is already wearing, so she stays Vicky and gets Lucia's clothes. With that:

- **The wardrobe works.** Clothes saved on a save game and clothes picked in the game's
  wardrobe appear on Vicky.
- **Every haircut at the barber works,** and each one keeps her own black and coloured
  hair colouring.
- **Makeup works,** with slight roughness at the edge of the lips.
- **She loads into a save standing in the proper pose,** as Lucia does.
- We also learned that any single piece of Lucia's clothing can be put on a Vicky look
  directly, which is the basis for mixing the two wardrobes later.

Clothes shops work the same way: buy an outfit and it goes onto her.

### What goes wrong in story scenes

- In some cutscenes the game lays its own pieces over her: one of Lucia's hairstyles, and
  skin layers that cover Vicky's freckles until the scene ends.
- A few scenes, the prison scene among them, build a look from nothing with Lucia's own
  body in it. Let through, that look turns her into Lucia on the spot.
- Our first attempt to catch those looks and rebuild them as "Vicky plus the scene's
  clothes" crashed the game in the prison scene. The rebuilt look needs its files loaded,
  and the way we asked for that is not allowed at that moment.

With VICKI WARDROBE off, none of this can happen. AUTO catches the second case, by giving
her your F1 look whenever a scene builds Lucia from nothing; it builds and loads nothing
itself, so the crash described above is not in it. AUTO does not catch the first case.

## Known issues in the alpha

- **Saves made as Vicky need VICKY MOD set to OFF, and a new save, before you play without
  the mod.** See "Removing the mod". After it, Lucia is in her default clothes, not the
  outfit she had.
- **The game's wardrobe adds to the look she is in.** For only the wardrobe's clothes, set
  VICKI LOOK to 14 first.
- **Vicky's own outfits and hairstyles are not in the game's wardrobe or barber yet.**
  They are chosen from F1.
- **With VICKI WARDROBE on AUTO or ON, a story scene can add Lucia's hairstyle or cover her
  freckles,** and with ON a scene can show Lucia. OFF never does.
- **Makeup from the game** can look slightly rough at the edge of the lips.
- **No lipstick** on any look, because the lipstick layer drew broken.
- **A look change from F1 can take a moment** in heavily scripted scenes. It lands when the
  game next dresses her.
- **Skin detail can come out differently from one outfit switch to the next.** If a colour
  is missing on her body after a switch, switch to another look and back.
- **A single brief flash to a low-detail model** can happen now and then, when the game
  re-dresses her in the look she already wears.
- **She keeps Lucia's voice.**
- **Keep a save from before you installed the mod,** in its own slot.

## Feedback

This is an alpha. If something breaks, please open an issue on the repository's Issues tab
and say what you did, which outfit number she was in, and what you saw.

## Future plans

This alpha is the first release, not the last. Development continues, and future releases
will build on it. In the order we expect to do them:

1. **Red lipstick, drawn properly.** An older screenshot shows the same layer looking
   right, so it can be done.
2. **The last brief flash,** fixed in a way that cannot leave the game waiting on a
   loading screen.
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
7. **Keeping up with new Darner versions** as their source is published.
8. **A form that works with a stock Darner program.** Today the mod has to be compiled in.
   The goal is an add-on for an unmodified `darner.exe`, so installing it needs no special
   build. Darner now loads DLLs from a mods folder, which is the way in.

## What you need

- Your own copy of the game, Xbox version 1.0.2.1. **The mod includes no game files and
  never will.**
- A PC that runs the game through Darner v2026.12.04.01.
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
  v2026.12.04.01 and rely on its internals. They also rely on fixed addresses of routines
  inside the game's own program, version 1.0.2.1. A different Darner version or a different
  game version needs the changes to be carried over and rebuilt.
- **How you get it.** Either use the ready-made build we provide, which is Darner
  v2026.12.04.01 compiled with the mod in it, or build it yourself: take the Darner
  v2026.12.04.01 source, add the mod's source files, and run
  `cargo build --release --locked -p darner`.

## What is in the download

- `darner-vicky.exe`: a ready-made build of Darner v2026.12.04.01 with the mod in it, so
  nothing has to be compiled.
- `Play-Vicky.cmd`: the start script. It switches the mod on and starts the game.
- `Restore-Lucia.cmd`: starts the game with VICKY MOD already off, for a save that shows
  Lucia invisible after the mod was removed.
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
