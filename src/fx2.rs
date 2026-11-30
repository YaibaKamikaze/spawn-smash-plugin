//! Specials' sounds + effects, and Spawn versions of the vanilla Ganon effect scripts he still runs (e.g. up air),
//! so none of Ganon's purple effects remain. Green = Spawn's hellfire (fx::GREEN). Hand / bone choices measured with hit_probe.py:
//!   neutral-B: both hands gather overhead (f3-12, air f2-9), push forward at the shot (ground f15, air f12);
//!   down-B: the LEFT fist rises (f9-18, up to y 48) and punches down (f21-27); air down-B: left fist raised;
//!   side-B: the opponent (Throw bone) is carried up f15-36 and slammed at f41.
//! Looping flames lit here (ganon_engokua_catch, ganon_majinken_hold) are killed by `cleanup` whenever Spawn is in a
//! motion that doesn't use them (being hit mid-move etc.).
use smash::{app::{lua_bind::*, sv_animcmd::*}, hash40, lib::lua_const::*, lua2cpp::*, phx::*};
use smash_script::*;
use smashline::{Priority::*, *};
use crate::fx::{run, Ev, GREEN};
use crate::normals::se;

unsafe fn green(agent: &mut L2CAgentBase) {
    macros::LAST_EFFECT_SET_COLOR(agent, GREEN.0, GREEN.1, GREEN.2);
}

unsafe fn flw(agent: &mut L2CAgentBase, f: f32, eff: &str, bone: &str, sc: f32) {
    frame(agent.lua_state_agent, f);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new(eff), Hash40::new(bone), 0, 0, 0, 0, 0, 0, sc, true);
        green(agent);
    }
}

unsafe fn off(agent: &mut L2CAgentBase, f: f32, eff: &str) {
    frame(agent.lua_state_agent, f);
    if macros::is_excute(agent) {
        macros::EFFECT_OFF_KIND(agent, Hash40::new(eff), false, true);
    }
}

unsafe fn at_top(agent: &mut L2CAgentBase, f: f32, eff: &str, y: f32, z: f32, sc: f32) {
    frame(agent.lua_state_agent, f);
    if macros::is_excute(agent) {
        macros::EFFECT(agent, Hash40::new(eff), Hash40::new("top"), 0, y, z, 0, 0, 0, sc, 0, 0, 0, 0, 0, 0, true);
        green(agent);
    }
}

// ---------------------------------------------------------------- neutral-B Necro Blast (+ Levitate's)
/// the green aura on both hands while he gathers = bodyfire.rs (handles; v1 Warlock-Punch hold + flash: purple-based,
/// lingered; v2 sys_flame: an orange-lit explosion). Nothing else here.
unsafe fn necro_fx(_agent: &mut L2CAgentBase, _gather: f32, _shot: f32, _y: f32, _z: f32) {}
unsafe fn necro_snd(agent: &mut L2CAgentBase, gather: f32, shot: f32) {
    se(agent, gather, "se_ganon_special_n01");
    se(agent, shot - 1.0, "se_ganon_swing_l");
    se(agent, shot, "vc_ganon_special_n01");      // SC2 "Die!"
}
pub unsafe extern "C" fn effect_specialn(a: &mut L2CAgentBase) {
    necro_fx(a, 3.0, 15.0, 13.5, 14.0);
    frame(a.lua_state_agent, 15.0);
    if macros::is_excute(a) {
        macros::LANDING_EFFECT(a, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 6, 0, 0, 0, 0.6, 0, 0, 0, 0,
                               0, 0, false);
    }
}
pub unsafe extern "C" fn sound_specialn(a: &mut L2CAgentBase) { necro_snd(a, 3.0, 15.0); }
pub unsafe extern "C" fn effect_specialairn(a: &mut L2CAgentBase) { necro_fx(a, 2.0, 12.0, 11.0, 12.5); }
pub unsafe extern "C" fn sound_specialairn(a: &mut L2CAgentBase) { necro_snd(a, 2.0, 12.0); }
pub unsafe extern "C" fn effect_lvspecialn(a: &mut L2CAgentBase) { necro_fx(a, 4.0, 16.0, 27.0, 13.0); }
pub unsafe extern "C" fn sound_lvspecialn(a: &mut L2CAgentBase) { necro_snd(a, 4.0, 16.0); }

// ---------------------------------------------------------------- air side-B whip (Simon's fair)
// lash f13-15; the tip is fully out on f15 at (y, z) in top space: fwd (9, 42), hi (25, 41), lw (-6, 39) (whip_probe)
unsafe fn whip_fx(agent: &mut L2CAgentBase, y: f32, z: f32) {
    at_top(agent, 15.0, "sys_attack_impact", y, z, 0.7);
}
unsafe fn whip_snd(agent: &mut L2CAgentBase) {
    se(agent, 11.0, "vc_ganon_attack06");
    se(agent, 12.0, "se_ganon_special_h03");     // Simon's whip lash (sound_build.py)
}
pub unsafe extern "C" fn effect_whipf(a: &mut L2CAgentBase) { whip_fx(a, 9.0, 42.0); }
pub unsafe extern "C" fn effect_whiphi(a: &mut L2CAgentBase) { whip_fx(a, 25.0, 41.0); }
pub unsafe extern "C" fn effect_whiplw(a: &mut L2CAgentBase) { whip_fx(a, -6.0, 39.0); }
pub unsafe extern "C" fn sound_whip(a: &mut L2CAgentBase) { whip_snd(a); }

// ---------------------------------------------------------------- up-B Levitate (aura: levitate.rs lv_frame)
pub unsafe extern "C" fn effect_lvstart(a: &mut L2CAgentBase) {
    frame(a.lua_state_agent, 1.0);
    if macros::is_excute(a) {
        macros::LANDING_EFFECT(a, Hash40::new("sys_whirlwind_l"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.0, 0, 0, 0,
                               0, 0, 0, false);
        macros::EFFECT(a, Hash40::new("ganon_engokua"), Hash40::new("top"), 0, 1, 0, 0, 0, 0, 0.4, 0, 0, 0, 0, 0, 0,
                       true);
        green(a);
    }
}
pub unsafe extern "C" fn sound_lvstart(a: &mut L2CAgentBase) {
    se(a, 1.0, "se_ganon_special_h01");
    se(a, 2.0, "vc_ganon_attack05");
}
pub unsafe extern "C" fn effect_lvexit(a: &mut L2CAgentBase) {
    frame(a.lua_state_agent, 20.0);
    if macros::is_excute(a) {
        macros::LANDING_EFFECT(a, Hash40::new("sys_landing_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.9, 0, 0,
                               0, 0, 0, 0, false);
    }
}
pub unsafe extern "C" fn sound_lvexit(a: &mut L2CAgentBase) { se(a, 20.0, "se_ganon_landing02"); }

// ---------------------------------------------------------------- down-B (ground) + air down-B
pub unsafe extern "C" fn effect_speciallw(a: &mut L2CAgentBase) {
    frame(a.lua_state_agent, 5.0);
    if macros::is_excute(a) {
        macros::LANDING_EFFECT(a, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.7, 0, 0, 0,
                               0, 0, 0, false);
    }
    // the rising left fist burns; arm trail over the rise and the punch
    flw(a, 7.0, "ganon_engokua_catch", "handl", 0.45);
    run(a, &[(8.0, Ev::Arm("l"))]);
    frame(a.lua_state_agent, 27.0);
    if macros::is_excute(a) {
        macros::LANDING_EFFECT(a, Hash40::new("sys_crown"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0,
                               false);
        macros::QUAKE(a, *CAMERA_QUAKE_KIND_M);
    }
    crate::fx::burst(a, "top", 0.0, 2.0, 9.0, 0.5);
    run(a, &[(28.0, Ev::Off)]);
    off(a, 28.0, "ganon_engokua_catch");
}
pub unsafe extern "C" fn sound_speciallw(a: &mut L2CAgentBase) {
    se(a, 6.0, "se_ganon_swing_m");
    se(a, 8.0, "se_ganon_special_n01");
    se(a, 20.0, "vc_ganon_special_l01");          // SC2 "Silence!"
    se(a, 22.0, "se_ganon_swing_l");
    se(a, 27.0, "se_common_bomb_m");
}
pub unsafe extern "C" fn effect_specialairlw(a: &mut L2CAgentBase) {
    flw(a, 1.0, "ganon_engokua_catch", "handl", 0.45);
}
pub unsafe extern "C" fn sound_specialairlw(a: &mut L2CAgentBase) {
    se(a, 1.0, "vc_ganon_special_l02");           // SC2 shout
    se(a, 2.0, "se_ganon_swing_l");
}
pub unsafe extern "C" fn effect_specialairlwend(a: &mut L2CAgentBase) {
    off(a, 0.0, "ganon_engokua_catch");
    frame(a.lua_state_agent, 3.0);
    if macros::is_excute(a) {
        macros::EFFECT(a, Hash40::new("ganon_engokua"), Hash40::new("top"), 0, 3, 9, 0, 0, 0, 0.55, 0, 0, 0, 0, 0, 0,
                       true);
        green(a);
        macros::LANDING_EFFECT(a, Hash40::new("sys_crown"), Hash40::new("top"), 0, 0, 9, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0,
                               false);
        macros::QUAKE(a, *CAMERA_QUAKE_KIND_S);
        ControlModule::set_rumble(a.module_accessor, Hash40::new("rbkind_explosionm"), 0, false, 0x50000000);
    }
}
pub unsafe extern "C" fn sound_specialairlwend(a: &mut L2CAgentBase) {
    se(a, 3.0, "se_common_bomb_m");
    se(a, 3.0, "se_ganon_smash_l02");
}

// ---------------------------------------------------------------- vanilla scripts Spawn still runs -> green
/// up air (Ganon's scissor kick, left leg 8-17): Spawn's leg trail instead of the two white arcs
pub unsafe extern "C" fn effect_attackairhi(a: &mut L2CAgentBase) { run(a, &[(6.0, Ev::Leg("l")), (18.0, Ev::Off)]); }

unsafe fn arc(agent: &mut L2CAgentBase, x: f32, y: f32, z: f32, rx: f32, ry: f32, rz: f32, sc: f32, rate: f32) {
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("sys_attack_arc_d"), Hash40::new("top"), x, y, z, rx, ry, rz, sc, true);
        green(agent);
        macros::LAST_EFFECT_SET_RATE(agent, rate);
    }
}
unsafe fn smoke(agent: &mut L2CAgentBase, eff: &str, x: f32, z: f32, sc: f32) {
    if macros::is_excute(agent) {
        macros::LANDING_EFFECT(agent, Hash40::new(eff), Hash40::new("top"), x, 0, z, 0, 0, 0, sc, 0, 0, 0, 0, 0, 0, false);
    }
}
pub unsafe extern "C" fn effect_cliffattack(a: &mut L2CAgentBase) {
    frame(a.lua_state_agent, 22.0);
    smoke(a, "sys_atk_smoke", -1.0, 0.0, 0.9);
    frame(a.lua_state_agent, 24.0);
    arc(a, 1.0, 10.0, 4.0, 0.0, 25.0, 25.0, 1.25, 2.0);
}
pub unsafe extern "C" fn effect_downattackd(a: &mut L2CAgentBase) {
    frame(a.lua_state_agent, 16.0);
    smoke(a, "sys_atk_smoke", -7.0, 0.0, 0.6);
    frame(a.lua_state_agent, 23.0);
    arc(a, -0.5, 10.0, 0.8, 180.0, -230.0, 90.0, 1.4, 1.5);
    frame(a.lua_state_agent, 25.0);
    smoke(a, "sys_landing_smoke", 14.0, 0.0, 1.0);
    off(a, 27.0, "sys_attack_arc_d");
}
pub unsafe extern "C" fn effect_downattacku(a: &mut L2CAgentBase) {
    frame(a.lua_state_agent, 15.0);
    smoke(a, "sys_whirlwind_l", 0.0, 0.0, 1.3);
    frame(a.lua_state_agent, 16.0);
    arc(a, -3.0, 6.0, -1.0, 0.0, 180.0, 15.0, 1.6, 1.7);
    off(a, 20.0, "sys_attack_arc_d");
    frame(a.lua_state_agent, 21.0);
    arc(a, 0.0, 5.5, 0.0, 0.0, 40.0, 13.0, 1.5, 1.2);
}
pub unsafe extern "C" fn effect_slipattack(a: &mut L2CAgentBase) {
    frame(a.lua_state_agent, 18.0);
    arc(a, 0.0, 7.0, 6.0, 0.0, 15.0, 0.0, 1.4, 1.8);
    frame(a.lua_state_agent, 19.0);
    smoke(a, "sys_whirlwind_l", 2.0, 2.5, 1.2);
    frame(a.lua_state_agent, 24.0);
    arc(a, -1.0, 8.5, -1.0, 0.0, 160.0, 15.0, 1.4, 2.0);
}
/// pummel: Ganon's (purple-tinted speedline) -> green
pub unsafe extern "C" fn effect_catchattack(a: &mut L2CAgentBase) {
    frame(a.lua_state_agent, 1.0);
    if macros::is_excute(a) {
        macros::FOOT_EFFECT(a, Hash40::new("sys_run_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0,
                            false);
        macros::EFFECT(a, Hash40::new("sys_attack_impact"), Hash40::new("top"), -1, 13, 8.3, 0, 0, 0, 1.5, 0, 0, 0, 0,
                       0, 0, true);
        green(a);
        macros::EFFECT_FOLLOW_NO_STOP(a, Hash40::new("sys_attack_speedline"), Hash40::new("top"), -4, 9, -1, -23, 25,
                                      0, 1, true);
        macros::LAST_PARTICLE_SET_COLOR(a, GREEN.0, GREEN.1, GREEN.2);
    }
}
/// entrance: Ganon's dark portal + purple body burn -> green
unsafe fn entry(a: &mut L2CAgentBase, x: f32) {
    if macros::is_excute(a) {
        macros::FLASH(a, 0, 0, 0, 0.8);
        macros::BURN_COLOR(a, 0.1, 1.2, 0.1, 0.4);
        macros::EFFECT(a, Hash40::new("ganon_entry"), Hash40::new("top"), x, 15, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, true);
        green(a);
        for _ in 0..5 {
            macros::EFFECT_FOLLOW(a, Hash40::new("ganon_entry_aura"), Hash40::new("emit"), 0, 0, 0, 0, 0, 0, 1, true);
            green(a);
        }
    }
    frame(a.lua_state_agent, 60.0);
    if macros::is_excute(a) {
        macros::BURN_COLOR_FRAME(a, 30, 0.1, 1.2, 0.1, 0);
        macros::FLASH_FRM(a, 30, 0, 0, 0, 0);
    }
    wait(a.lua_state_agent, 30.0);
    if macros::is_excute(a) {
        macros::BURN_COLOR_NORMAL(a);
        macros::COL_NORMAL(a);
    }
}
pub unsafe extern "C" fn effect_entryl(a: &mut L2CAgentBase) { entry(a, -6.0); }
pub unsafe extern "C" fn effect_entryr(a: &mut L2CAgentBase) { entry(a, 6.0); }

// ---------------------------------------------------------------- safety net for the looping flames
unsafe extern "C" fn cleanup(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let m = MotionModule::motion_kind(boma);
    let hold = [hash40("special_n"), hash40("special_air_n"), hash40("lv_special_n")];
    if !hold.contains(&m) {
        EffectModule::kill_kind(boma, Hash40::new("ganon_majinken_hold"), false, true);
        // the Necro Blast hand fire; bodyfire.rs's own flames (Levitate, side-B wind-up) are handles, killed there
        if !crate::levitate::active_fx(boma) && m != hash40("special_s_start") {
            EffectModule::kill_kind(boma, Hash40::new("sys_flame"), false, true);
        }
    }
    let catch = [hash40("special_lw"), hash40("special_air_lw"), hash40("special_s"), hash40("attack_hi4"),
                 hash40("attack_hi4_f"), hash40("attack_hi4_b"), hash40("throw_f"), hash40("throw_hi"),
                 hash40("throw_lw")];
    if !catch.contains(&m) && !crate::levitate::active(boma) {
        EffectModule::kill_kind(boma, Hash40::new("ganon_engokua_catch"), false, true);
    }
    // side-B wind-up glows (the Levitate aura is a handle in levitate.rs, killed there)
    if m != hash40("special_s_start") && !crate::levitate::active(boma) {
        EffectModule::kill_kind(boma, Hash40::new("sys_aura_light"), false, true);
    }
}

pub fn install(agent: &mut Agent) {
    agent
        .acmd("effect_attackairhi", effect_attackairhi, Low)
        .acmd("effect_cliffattack", effect_cliffattack, Low)
        .acmd("effect_downattackd", effect_downattackd, Low)
        .acmd("effect_downattacku", effect_downattacku, Low)
        .acmd("effect_slipattack", effect_slipattack, Low)
        .acmd("effect_catchattack", effect_catchattack, Low)
        .acmd("effect_entryl", effect_entryl, Low)
        .acmd("effect_entryr", effect_entryr, Low)
        .acmd("effect_lvstart", effect_lvstart, Low)
        .acmd("sound_lvstart", sound_lvstart, Low)
        .acmd("effect_lvexit", effect_lvexit, Low)
        .acmd("sound_lvexit", sound_lvexit, Low)
        .acmd("effect_lvspecialn", effect_lvspecialn, Low)
        .acmd("sound_lvspecialn", sound_lvspecialn, Low)
        .on_line(Main, cleanup);
}
