//! Spawn's effects: green necroplasm swing TRAILS on the axe and on the kicking
//! legs, plus green hellfire bursts on the big hits. Every effect script of the normals / aerials / Levitate attacks
//! is a frame-sorted timeline here (`run`), so trails, dust and bursts stay in one place.
//!
//! Trail texture: tex_spawn_axe1.nutexb = Ganon's gold sword trail recoloured green (same format R8G8B8A8 sRGB
//! 256x256), shipped in the mod's one-slot effect folders (effect/fighter/ganon/trail_c96 / trail_c97, loaded by One
//! Slot Effects), so vanilla Ganon never sees it. Second texture = Ganon's own fade mask tex_ganon_sword2 (greyscale,
//! colourless).
use smash::{app::{sv_animcmd::*}, lib::lua_const::*, lua2cpp::*, phx::*};
use smash_script::*;

pub const GREEN: (f32, f32, f32) = (0.25, 1.0, 0.2);
const TEX1: &str = "tex_spawn_axe1";
const TEX2: &str = "tex_ganon_sword2";

#[derive(Clone, Copy)]
pub enum Ev {
    /// axe trail on (grip -> head along the haft, on haver = the visible axe)
    Axe,
    /// leg trail on ("l" / "r": shin -> foot along the knee bone)
    Leg(&'static str),
    /// arm trail on ("l" / "r": forearm -> fist along ArmL / ArmR; the fist is 3.14 out)
    Arm(&'static str),
    /// every trail off
    Off,
    /// ground dust in front (z)
    Dust(f32),
    /// green flame following the axe head (ganon_engokua_catch), scale; FlameOff kills it
    AxeFlame(f32),
    FlameOff,
    /// ground smoke kinds kept from the old scripts
    Smoke(f32, f32),
    DownSmoke(f32),
    QuakeS,
}
use Ev::*;

unsafe fn trail(agent: &mut L2CAgentBase, bone: &str, a: (f32, f32, f32), b: (f32, f32, f32), len: u64) {
    macros::AFTER_IMAGE4_ON_arg29(agent, Hash40::new(TEX1), Hash40::new(TEX2), len, Hash40::new(bone), a.0, a.1, a.2,
                                  Hash40::new(bone), b.0, b.1, b.2, true, Hash40::new("null"), Hash40::new(bone),
                                  0, 0, 0, 0, 0, 0, 1, 0, *EFFECT_AXIS_X, 0, *TRAIL_BLEND_ALPHA, 101,
                                  *TRAIL_CULL_NONE, 1.3, 0.1);
}

pub unsafe fn run(agent: &mut L2CAgentBase, evs: &[(f32, Ev)]) {
    for &(f, e) in evs {
        frame(agent.lua_state_agent, f);
        if !macros::is_excute(agent) {
            continue;
        }
        match e {
            Axe => trail(agent, "haver", (0.0, 0.5, 0.0), (0.0, 7.5, 0.0), 6),
            Leg(s) => trail(agent, if s == "l" { "kneel" } else { "kneer" }, (1.5, 0.0, 0.0), (6.8, 0.0, 0.0), 5),
            Arm(s) => trail(agent, if s == "l" { "arml" } else { "armr" }, (0.0, 0.0, 0.0), (4.6, 0.0, 0.0), 5),
            Off => macros::AFTER_IMAGE_OFF(agent, 3),
            Dust(z) => macros::LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, z, 0, 0, 0,
                                              0.8, 0, 0, 0, 0, 0, 0, false),
            AxeFlame(sc) => {
                macros::EFFECT_FOLLOW(agent, Hash40::new("ganon_engokua_catch"), Hash40::new("haver"), 0, 4.5, 0, 0, 0,
                                      0, sc, true);
                macros::LAST_EFFECT_SET_COLOR(agent, GREEN.0, GREEN.1, GREEN.2);
            }
            FlameOff => macros::EFFECT_OFF_KIND(agent, Hash40::new("ganon_engokua_catch"), false, true),
            Smoke(z, sc) => macros::LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, z, 0,
                                                   0, 0, sc, 0, 0, 0, 0, 0, 0, false),
            DownSmoke(sc) => macros::LANDING_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 0,
                                                    0, 0, 0, sc, 0, 0, 0, 0, 0, 0, false),
            QuakeS => macros::QUAKE(agent, *CAMERA_QUAKE_KIND_S),
        }
    }
}

// ---------------------------------------------------------------- timelines (motion frames; hit windows from the
// game scripts: trail on ~2-3 frames before the hit, off 1 frame after it)
// jab 1-2-3 (hits 10-13 / 19-22 / 31-35)
pub unsafe extern "C" fn attack11(a: &mut L2CAgentBase) { run(a, &[(8.0, Axe), (14.0, Off)]); }
pub unsafe extern "C" fn attack12(a: &mut L2CAgentBase) { run(a, &[(16.0, Axe), (23.0, Off)]); }
pub unsafe extern "C" fn attack13(a: &mut L2CAgentBase) { run(a, &[(28.0, Axe), (33.0, Dust(12.0)), (36.0, Off)]); }
// f-tilt 1-2 (13-16 / 18-22), u-tilt (18-22), d-tilt kick (left leg 12-17)
pub unsafe extern "C" fn attacks3(a: &mut L2CAgentBase) { run(a, &[(11.0, Axe), (17.0, Off)]); }
pub unsafe extern "C" fn attacks3s2(a: &mut L2CAgentBase) { run(a, &[(15.0, Axe), (23.0, Off)]); }
pub unsafe extern "C" fn attackhi3(a: &mut L2CAgentBase) { run(a, &[(15.0, Axe), (23.0, Off)]); }
pub unsafe extern "C" fn attacklw3(a: &mut L2CAgentBase) { run(a, &[(10.0, Leg("l")), (13.0, Dust(8.0)), (18.0, Off)]); }
// f-smash (stun 17-19, big hit 47-51). The green burst on the axe head was removed
pub unsafe extern "C" fn attacks4(a: &mut L2CAgentBase) {
    run(a, &[(15.0, Axe), (16.0, Dust(8.0)), (20.0, Off), (44.0, Axe), (48.0, Dust(10.0)), (52.0, Off)]);
}
// u-smash Hell Spiral (16-25): green flame rides the axe up the spiral
pub unsafe extern "C" fn attackhi4(a: &mut L2CAgentBase) {
    run(a, &[(13.0, Axe), (16.0, AxeFlame(0.6)), (26.0, Off), (26.0, FlameOff)]);
}
// d-smash Shadow Spinner (right leg 15-23, left leg 28-33)
pub unsafe extern "C" fn attacklw4(a: &mut L2CAgentBase) {
    run(a, &[(13.0, Leg("r")), (16.0, Dust(0.0)), (24.0, Off), (26.0, Leg("l")), (29.0, Dust(6.0)), (34.0, Off)]);
}
// dash attack 66K (right leg 22-29)
pub unsafe extern "C" fn attackdash(a: &mut L2CAgentBase) {
    run(a, &[(19.0, Leg("r")), (26.0, Dust(10.0)), (30.0, Off)]);
}
// aerials: nair right foot 3-19 (trail over the snap), fair left knee / foot 8-19, bair axe 17-20, dair both legs
pub unsafe extern "C" fn airn(a: &mut L2CAgentBase) { run(a, &[(2.0, Leg("r")), (11.0, Off)]); }
pub unsafe extern "C" fn airf(a: &mut L2CAgentBase) { run(a, &[(6.0, Leg("l")), (13.0, Off)]); }
pub unsafe extern "C" fn airb(a: &mut L2CAgentBase) { run(a, &[(14.0, Axe), (21.0, Off)]); }
pub unsafe extern "C" fn airlw(a: &mut L2CAgentBase) { run(a, &[(13.0, Leg("l")), (13.0, Leg("r")), (31.0, Off)]); }
// Levitate attacks (n 15-18, s 14-17, hi 20-23, lw 18-21, special_lw legs 11-20)
pub unsafe extern "C" fn lvattackn(a: &mut L2CAgentBase) { run(a, &[(12.0, Axe), (19.0, Off)]); }
pub unsafe extern "C" fn lvattacks(a: &mut L2CAgentBase) {
    run(a, &[(11.0, Axe), (16.0, Smoke(13.0, 0.8)), (16.0, QuakeS), (18.0, Off)]);
}
pub unsafe extern "C" fn lvattackhi(a: &mut L2CAgentBase) { run(a, &[(17.0, Axe), (24.0, Off)]); }
pub unsafe extern "C" fn lvattacklw(a: &mut L2CAgentBase) {
    run(a, &[(15.0, Axe), (18.0, Smoke(10.0, 0.7)), (22.0, Off)]);
}
pub unsafe extern "C" fn lvspeciallw(a: &mut L2CAgentBase) {
    run(a, &[(9.0, Leg("l")), (9.0, Leg("r")), (19.0, DownSmoke(0.8)), (20.0, Off)]);
}

/// a green burst from another module's script (side-B slam, down-B impact)
pub unsafe fn burst(agent: &mut L2CAgentBase, bone: &str, x: f32, y: f32, z: f32, sc: f32) {
    if macros::is_excute(agent) {
        macros::EFFECT(agent, Hash40::new("ganon_engokua"), Hash40::new(bone), x, y, z, 0, 0, 0, sc, 0, 0, 0, 0, 0, 0,
                       true);
        macros::LAST_EFFECT_SET_COLOR(agent, GREEN.0, GREEN.1, GREEN.2);
    }
}
