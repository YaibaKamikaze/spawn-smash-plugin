# Spawn for Super Smash Bros. Ultimate — moveset plugin

Source code of the moveset plugin (`plugin.nro`) from the **Spawn** mod for Super Smash Bros. Ultimate 13.0.5.
Spawn is his own character on the character select screen: he lives on Ganondorf's added costume slots
**c96** and **c97** (via The CSK Collection), and vanilla Ganondorf is left untouched.

This repository is **code only**. The mod's models, animations, sounds and UI are not here; get the playable mod
from its GameBanana page.

## What the plugin does

Everything Spawn does differently from Ganondorf, only on slots c96 / c97:

| File | What it does |
|---|---|
| `lib.rs` | entry point, slot list (`SLOTS`), registers everything on the `ganon` agent |
| `axe.rs` | keeps Spawn's axe (Ganon's sword article) in his hand; hides it during the MK11 moves |
| `normals.rs`, `strings.rs` | jab, tilts, smash attacks (incl. U-smash angling), dash attack, the F-tilt / jab strings |
| `aerials.rs` | nair, fair, bair, dair (spike, then drill) |
| `dodge.rs` | roll cancel frames, spot dodge into up air |
| `specials.rs` + `victim.rs` | ground side-B **Unholy Veil**: armored command grab; Spawn drives the grabbed opponent's animation himself (no hooks) |
| `whip.rs` | air side-B: chargeable, aimable whip, once per airtime |
| `necro.rs` | neutral-B **Necro Blast**: a cloned projectile with its own model, chargeable, angled down in the air |
| `levitate.rs` | up-B **Levitate**: ground levitation with its own attacks, air flight with aerials; smash attacks that hit can cancel into it |
| `downb.rs` | down-B **Heaven and Hell**: rising multi-hit + downward punch; air version |
| `throwfx.rs` | throws with a green hellfire finisher, back throw |
| `taunts.rs` | taunts are voice lines only (no animation) |
| `hitsnd.rs` | SC2 slash sounds only when an axe hitbox actually hits |
| `fx.rs`, `fx2.rs`, `bodyfire.rs` | green trails, green-tinted effects, green body fire |

Comments mention tools such as `tools/smash/hit_probe.py`. Those are the author's private asset-building scripts,
not part of this repository; they only explain where a frame number or offset came from.

## Building

Requirements: Rust with [cargo-skyline](https://github.com/jam1garner/cargo-skyline) (built with cargo-skyline
3.5.0 and its `skyline-v3` toolchain).

```sh
cargo skyline build --release
```

The output is `target/aarch64-skyline-switch/release/libspawn_plugin.nro`. Rename it to `plugin.nro` and put it in
the mod folder (`sd:/ultimate/mods/Spawn/plugin.nro`); ARCropolis loads a mod folder's `plugin.nro` by itself.

The plugin is built against **Smashline 2.0.1** (`Cargo.toml` pins the tag); the `libsmashline_plugin.nro` the
player has installed must be the same version.

## Runtime requirements

Same as the mod: ARCropolis, Smashline 2, NRO Hook, lib_paramconfig, The CSK Collection, One Slot Effects
(on Smash Ultimate 13.0.5).

## Credits

- Spawn © Todd McFarlane
- Soulcalibur II (model and most moves)
- Mortal Kombat 11
- Victory theme: "Scattering the Ashes" by Trivium
- Mod by Netro

This plugin was written with heavy help from an AI coding assistant (Claude); it is published so the code can be
read, checked and reused.

## License

The code in this repository is released under the [MIT License](LICENSE). It covers the code only; the characters,
games and music named above belong to their owners.
