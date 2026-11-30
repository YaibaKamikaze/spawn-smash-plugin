//! Spawn = Ganondorf's ADDED costume slots c96 (SC2 1P) + c97 (SC2 2P alt) (own CSS entry ui_chara_spawn via the CSK Collection's
//! color_start_index; vanilla Ganon c00-c07 untouched): move logic, hitboxes and the axe for the new animations.
//!
//! Timing comes from the animations themselves: `tools/smash/hit_probe.py` measured, per motion, which limb
//! strikes and on which motion frames (and the SC2 README's active frames agree). `rate()` then maps each phase of a
//! motion (wind-up, active, recovery) onto Smash game frames, so the long SC2 wind-ups and recoveries play faster
//! without editing the animations. Cancel frames and the new jab entries live in motion_list.bin
//! (`motion_list_patch.py`), the jab combo count in fighter_param.prc.
//!
//! Note: comments name the author's private asset tools (`tools/smash/*.py`: animation retargeting, hitbox probes,
//! sound / model builders). They are not part of this repository; the names only say where a number came from.
#![feature(proc_macro_hygiene)]
#![allow(non_snake_case, unused_unsafe, static_mut_refs)]

mod axe;
mod normals;
mod aerials;
mod strings;
mod dodge;
mod specials;
mod victim;
mod whip;
mod downb;
mod necro;
mod levitate;
mod throwfx;
mod fx;
mod fx2;
mod bodyfire;
mod taunts;
mod hitsnd;

use smashline::*;

/// Spawn's costume slots (FIGHTER_INSTANCE_WORK_ID_INT_COLOR): Ganon's added slots c96 (SC2 1P) and c97 (SC2 2P).
pub const SLOTS: [i32; 2] = [96, 97];

/// is this fighter colour one of Spawn's costumes
pub fn is_spawn_color(color: i32) -> bool {
    SLOTS.contains(&color)
}

#[skyline::main(name = "spawn_plugin")]
pub fn main() {
    necro::install_weapon();      // the Necro Blast projectile (cloned weapon) - before the agents
    let mut agent = Agent::new("ganon");
    agent.set_costume(SLOTS.iter().map(|&c| c as usize).collect());
    axe::install(&mut agent);
    normals::install(&mut agent);
    aerials::install(&mut agent);
    strings::install(&mut agent);
    dodge::install(&mut agent);
    // side-B: GROUND Unholy Veil (specials.rs); the air side-B is the whip (whip.rs)
    specials::install(&mut agent);
    victim::install_agent(&mut agent);  // side-B victim driven from Spawn's side (v2: no hooks, no NRO Hook)
    whip::install(&mut agent);   // AIR side-B: the whip (Simon fair + Corrin side-B feel)
    downb::install(&mut agent);  // down-B Heaven and Hell (MK11) + air down-B MK11 down-punch
    necro::install(&mut agent);  // neutral-B Necro Blast (SC2), projectile in necro.rs
    levitate::install(&mut agent);  // up-B Levitate (SC2): ground levitation + air flight
    taunts::install(&mut agent);    // taunts = SC2 voice lines only, no motion; the vanilla taunt command is masked
    hitsnd::install(&mut agent);    // SC2 axe slash sounds, only when an axe hitbox hits
    throwfx::install(&mut agent);    // throws: Ganon's F / U / D + green hellfire burst, Simon's back throw
    bodyfire::install(&mut agent);   // green fire all over him: Levitate + side-B wind-up
    fx2::install(&mut agent);        // specials' sounds / effects, Spawn versions of vanilla effect scripts
    agent.install();
}
