The Vicky Mod, alpha 3: source

changed-files\   the ten files that differ from Darner v2026.12.03.02, in their places in
                 Darner's source tree. Two are new (crates\darner-hle\src\playermodel.rs and
                 crates\darner-hle\src\modules\dataswap.rs), eight are changed.
Darner-v2026.12.03.02-with-VickyMod-alpha3-source.zip
                 the complete source darner-vicky.exe was built from: Darner v2026.12.03.02
                 with those ten files in place.

To build it yourself: unpack the zip (or put the ten files over a copy of the Darner
v2026.12.03.02 source) and run, in that folder:
    cargo build --release --locked -p darner
The program is then target\release\darner.exe.

Darner is by TrustNo1 and licensed GPL-3.0-or-later (see LICENSE). These changes were made
in November and December 2026 and are released under the same licence.