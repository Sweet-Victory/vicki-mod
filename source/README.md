# Source of the Vicky Mod (alpha 3.1)

The mod is a set of changes to [Darner](https://git.gtahub.st/TrustNo1/Darner) v2026.12.03.02. This folder holds:

- the ten source files that differ from Darner v2026.12.03.02, in their places in Darner's source tree. Two are new (`crates/darner-hle/src/playermodel.rs` and `crates/darner-hle/src/modules/dataswap.rs`); eight are changed.
- the three small files that go beside the game: `Play-Vicky.cmd`, `Restore-Lucia.cmd` and `vicky-rules.txt`.

To build it yourself, put the ten files over a copy of the Darner v2026.12.03.02 source and run:

```
cargo build --release --locked -p darner
```

The program is then `target\release\darner.exe`. The release zip on the Releases page holds the ready-made program and the complete source it was built from.

Darner is by TrustNo1 and licensed GPL-3.0-or-later (see `LICENSE`). These changes are released under the same licence.