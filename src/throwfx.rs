//! Throws: forward / up / down = the throw animations Spawn already has (Ganon's
//! throws retargeted), ending in a GREEN HELLFIRE burst on the held opponent: several small flame hits with hitstop,
//! then a heavier last flame hit, then the launch. Back throw = Simon's back throw (retargeted + refit to Spawn's
//! hands: tools/smash/throw_refit.py; the opponent plays Simon's thrown_b motions, shipped in c96), Simon's timing.
//! (The shelved SC2 cinematic throws are in throws.rs, not registered.)
//!
//! Flame hits are catch-only (AttackModule::set_catch_only_all, as Ganon's own throw punches): they only hit the
//! opponent being thrown, on the "throw" bone they hang from. The motion is slowed over the burst (F / U: motion
//! frames 11-13, the release pose) so the opponent stays in his hands while it burns.
use smash::{app::{lua_bind::*, sv_animcmd::*}, lib::lua_const::*, lua2cpp::*, phx::*};
use smash_script::*;
use smashline::{Priority::*, *};

/// Spawn's green hellfire (Necro Blast, air down-B)
const GREEN: (f32, f32, f32) = (0.25, 1.0, 0.2);

unsafe fn target(agent: &mut L2CAgentBase) -> (u64, u64, u64) {
    (WorkModule::get_int64(agent.module_accessor, *FIGHTER_STATUS_THROW_WORK_INT_TARGET_OBJECT),
     WorkModule::get_int64(agent.module_accessor, *FIGHTER_STATUS_THROW_WORK_INT_TARGET_HIT_GROUP),
     WorkModule::get_int64(agent.module_accessor, *FIGHTER_STATUS_THROW_WORK_INT_TARGET_HIT_NO))
}

/// the throw's launch (ATTACK_ABS THROW) + the usual catch attack
unsafe fn setup(agent: &mut L2CAgentBase, dmg: f32, ang: u64, kbg: i32, bkb: i32) {
    if macros::is_excute(agent) {
        macros::ATTACK_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_THROW, 0, dmg, ang, kbg, 0, bkb, 0.0, 1.0,
                           *ATTACK_LR_CHECK_F, 0.0, true, Hash40::new("collision_attr_normal"),
                           *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_THROW);
        macros::ATTACK_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_CATCH, 0, 3.0, 361, 100, 0, 60, 0.0, 1.0,
                           *ATTACK_LR_CHECK_F, 0.0, true, Hash40::new("collision_attr_normal"),
                           *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_THROW);
    }
}

unsafe fn release(agent: &mut L2CAgentBase, f: f32, turn: bool) {
    frame(agent.lua_state_agent, f);
    if macros::is_excute(agent) {
        if turn {
            macros::REVERSE_LR(agent);
        }
        let (o, g, n) = target(agent);
        macros::ATK_HIT_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_THROW, Hash40::new("throw"), o, g, n);
        AttackModule::clear_all(agent.module_accessor);
    }
}

/// one catch-only flame hit on the opponent (on the "throw" bone); cleared again by the next one / clear_all
unsafe fn flame_hit(agent: &mut L2CAgentBase, f: f32, dmg: f32, lag: f32, last: bool) {
    frame(agent.lua_state_agent, f);
    if macros::is_excute(agent) {
        AttackModule::clear_all(agent.module_accessor);
        let lvl = if last { *ATTACK_SOUND_LEVEL_L } else { *ATTACK_SOUND_LEVEL_M };
        macros::ATTACK(agent, 0, 0, Hash40::new("throw"), dmg, 80, 100, 0, 30, 6.0, 0.0, 0.0, 0.0, None, None, None,
                       lag, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false,
                       false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL,
                       *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), lvl,
                       *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_NONE);
        AttackModule::set_catch_only_all(agent.module_accessor, true, false);
    }
}

/// the burst: `hits` small hits from `f0` every `step` motion frames, then the heavy one
unsafe fn burst(agent: &mut L2CAgentBase, f0: f32, step: f32, hits: i32) {
    for i in 0..hits {
        flame_hit(agent, f0 + step * i as f32, 1.2, 1.3, false);
    }
    flame_hit(agent, f0 + step * hits as f32, 3.0, 2.2, true);
}

/// green flames on the opponent from f0 (lingering fire), a green explosion at `fin`, fire put out at `off`
unsafe fn flames(agent: &mut L2CAgentBase, f0: f32, step: f32, hits: i32, off: f32) {
    frame(agent.lua_state_agent, f0);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("ganon_engokua_catch"), Hash40::new("throw"), 0, 0, 0, 0, 0, 0, 1.0,
                              true);
        macros::LAST_EFFECT_SET_COLOR(agent, GREEN.0, GREEN.1, GREEN.2);
    }
    for i in 0..hits {
        frame(agent.lua_state_agent, f0 + step * i as f32);
        if macros::is_excute(agent) {
            macros::EFFECT(agent, Hash40::new("ganon_majinken"), Hash40::new("throw"), 0, 0, 0, 0, 0, 0, 0.45, 2, 2, 2,
                           0, 0, 0, true);
            macros::LAST_EFFECT_SET_COLOR(agent, GREEN.0, GREEN.1, GREEN.2);
        }
    }
    frame(agent.lua_state_agent, f0 + step * hits as f32);
    if macros::is_excute(agent) {
        macros::EFFECT(agent, Hash40::new("ganon_engokua"), Hash40::new("throw"), 0, 0, 0, 0, 0, 0, 0.6, 0, 0, 0, 0,
                       0, 0, true);
        macros::LAST_EFFECT_SET_COLOR(agent, GREEN.0, GREEN.1, GREEN.2);
    }
    frame(agent.lua_state_agent, off);
    if macros::is_excute(agent) {
        macros::EFFECT_OFF_KIND(agent, Hash40::new("ganon_engokua_catch"), false, true);
    }
}

unsafe fn burst_sounds(agent: &mut L2CAgentBase, f0: f32, step: f32, hits: i32) {
    frame(agent.lua_state_agent, f0);
    if macros::is_excute(agent) {
        macros::PLAY_SE(agent, Hash40::new("se_ganon_special_n01"));
    }
    frame(agent.lua_state_agent, f0 + step * hits as f32);
    if macros::is_excute(agent) {
        macros::PLAY_SE(agent, Hash40::new("se_common_bomb_m"));
    }
}

unsafe fn burst_expr(agent: &mut L2CAgentBase, f0: f32, step: f32, hits: i32) {
    frame(agent.lua_state_agent, f0);
    if macros::is_excute(agent) {
        ControlModule::set_rumble(agent.module_accessor, Hash40::new("rbkind_attackm"), 0, false, 0x50000000);
    }
    frame(agent.lua_state_agent, f0 + step * hits as f32);
    if macros::is_excute(agent) {
        macros::QUAKE(agent, *CAMERA_QUAKE_KIND_M);
        macros::RUMBLE_HIT(agent, Hash40::new("rbkind_attackl"), 0);
    }
}

// ---------------------------------------------------------------- forward / up: punch f11, burst, release f13
// Ganon's: punch f11 (catch-only, 5 / 10 dmg), release f13. Now: motion f11-13 in 16 game frames (the burst holds
// the release pose), punch f11, 3 flame hits 11.4 / 11.8 / 12.2 + the heavy one 12.6, release 13 (each flame hit
// clears the previous hitboxes, so the first one comes after the punch; the heavy one must be before the release,
// which clears everything on its frame).
const FB0: f32 = 11.4;
const FSTEP: f32 = 0.4;
const FHITS: i32 = 3;

unsafe fn punch(agent: &mut L2CAgentBase, dmg: f32, ang: u64) {
    frame(agent.lua_state_agent, 11.0);
    if macros::is_excute(agent) {
        macros::ATTACK(agent, 1, 0, Hash40::new("armr"), dmg, ang, 100, 0, 30, 5.0, 4.8, 0.0, 0.0, None, None, None,
                       1.2, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false,
                       false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL,
                       *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L,
                       *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_PUNCH);
        AttackModule::set_catch_only_all(agent.module_accessor, true, false);
    }
}

unsafe extern "C" fn game_throwf(agent: &mut L2CAgentBase) {
    setup(agent, 5.0, 43, 70, 68);   // vanilla 8 (+ punch 5); now punch 3 + flames 3 x 1.2 + 3 + 5 = 14.6
    frame(agent.lua_state_agent, 11.0);
    macros::FT_MOTION_RATE_RANGE(agent, 11.0, 13.0, 16.0);
    punch(agent, 3.0, 80);
    if macros::is_excute(agent) {
        macros::CHECK_FINISH_CAMERA(agent, 17, 9);
    }
    burst(agent, FB0, FSTEP, FHITS);
    frame(agent.lua_state_agent, 13.0);
    macros::FT_MOTION_RATE(agent, 1.0);
    release(agent, 13.0, false);
}
unsafe extern "C" fn effect_throwf(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 9.0);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("sys_attack_arc"), Hash40::new("top"), -3, 17, 2.5, 0, -45, 50, 0.85, true);
    }
    frame(agent.lua_state_agent, 11.0);
    if macros::is_excute(agent) {
        macros::LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
    }
    flames(agent, FB0, FSTEP, FHITS, 13.0);
}
unsafe extern "C" fn sound_throwf(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 2.0);
    if macros::is_excute(agent) {
        macros::PLAY_SE(agent, Hash40::new("se_common_throw_01"));
    }
    frame(agent.lua_state_agent, 9.0);
    if macros::is_excute(agent) {
        macros::PLAY_SE(agent, Hash40::new("se_common_throw_02"));
        macros::PLAY_SEQUENCE(agent, Hash40::new("seq_ganon_rnd_attack"));
    }
    burst_sounds(agent, FB0, FSTEP, FHITS);
}
unsafe extern "C" fn expression_throwf(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::FT_ATTACK_ABS_CAMERA_QUAKE(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_THROW, *CAMERA_QUAKE_KIND_NONE);
        slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE, *SLOPE_STATUS_LR);
    }
    burst_expr(agent, FB0, FSTEP, FHITS);
}

unsafe extern "C" fn game_throwhi(agent: &mut L2CAgentBase) {
    setup(agent, 3.0, 90, 105, 70);  // vanilla 3 (+ punch 10); now punch 5 + flames 3 x 1.2 + 3 + 3 = 14.6
    frame(agent.lua_state_agent, 11.0);
    macros::FT_MOTION_RATE_RANGE(agent, 11.0, 13.0, 16.0);
    punch(agent, 5.0, 140);
    if macros::is_excute(agent) {
        macros::CHECK_FINISH_CAMERA(agent, -1, 28);
    }
    burst(agent, FB0, FSTEP, FHITS);
    frame(agent.lua_state_agent, 13.0);
    macros::FT_MOTION_RATE(agent, 1.0);
    release(agent, 13.0, false);
}
unsafe extern "C" fn effect_throwhi(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 11.0);
    if macros::is_excute(agent) {
        macros::LANDING_EFFECT(agent, Hash40::new("sys_landing_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, false);
    }
    flames(agent, FB0, FSTEP, FHITS, 13.0);
}
unsafe extern "C" fn sound_throwhi(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 2.0);
    if macros::is_excute(agent) {
        macros::PLAY_SE(agent, Hash40::new("se_common_throw_02"));
        macros::PLAY_SEQUENCE(agent, Hash40::new("seq_ganon_rnd_attack"));
    }
    burst_sounds(agent, FB0, FSTEP, FHITS);
}
unsafe extern "C" fn expression_throwhi(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::FT_ATTACK_ABS_CAMERA_QUAKE(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_THROW, *CAMERA_QUAKE_KIND_NONE);
        slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE, *SLOPE_STATUS_LR);
    }
    burst_expr(agent, FB0, FSTEP, FHITS);
}

// ---------------------------------------------------------------- down: slam f14-15, burst on the floor, release f23
// Ganon's: slam lands f14-15, release f23 (no hit before). Now flame hits 15 / 17 / 19 + the heavy one 21 (the
// opponent lies under him), release 23. Motion speed unchanged (8 frames + the hitstop).
const LB0: f32 = 15.0;
const LSTEP: f32 = 2.0;
const LHITS: i32 = 3;

unsafe extern "C" fn game_throwlw(agent: &mut L2CAgentBase) {
    setup(agent, 3.0, 65, 50, 70);   // vanilla 7; now flames 3 x 1.2 + 3 + 3 = 9.6
    burst(agent, LB0, LSTEP, LHITS);
    frame(agent.lua_state_agent, 22.0);
    if macros::is_excute(agent) {
        macros::CHECK_FINISH_CAMERA(agent, 11, 0);
    }
    release(agent, 23.0, false);
}
unsafe extern "C" fn effect_throwlw(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 14.0);
    if macros::is_excute(agent) {
        macros::LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), -2, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
        macros::LANDING_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 12, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
        macros::EFFECT(agent, Hash40::new("sys_crown"), Hash40::new("top"), 12, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
    }
    flames(agent, LB0, LSTEP, LHITS, 23.0);
}
unsafe extern "C" fn sound_throwlw(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 10.0);
    if macros::is_excute(agent) {
        macros::PLAY_SE(agent, Hash40::new("se_common_throw_03"));
        macros::PLAY_SEQUENCE(agent, Hash40::new("seq_ganon_rnd_attack"));
    }
    frame(agent.lua_state_agent, 15.0);
    if macros::is_excute(agent) {
        macros::PLAY_DOWN_SE(agent, Hash40::new("se_common_down_m_01"));
    }
    burst_sounds(agent, LB0, LSTEP, LHITS);
}
unsafe extern "C" fn expression_throwlw(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE, *SLOPE_STATUS_LR);
    }
    frame(agent.lua_state_agent, 12.0);
    if macros::is_excute(agent) {
        slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE_INTP, *SLOPE_STATUS_TOP, 3);
    }
    burst_expr(agent, LB0, LSTEP, LHITS);
    frame(agent.lua_state_agent, 48.0);
    if macros::is_excute(agent) {
        slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE_INTP, *SLOPE_STATUS_LR, 6);
    }
}

// ---------------------------------------------------------------- back: Simon's (swing down past his side, release
// up behind him f18 with REVERSE_LR, as Simon's own script). Simon 7 dmg 44 / 70 / 75 -> Spawn 10 dmg.
unsafe extern "C" fn game_throwb(agent: &mut L2CAgentBase) {
    setup(agent, 10.0, 44, 70, 75);
    frame(agent.lua_state_agent, 17.0);
    if macros::is_excute(agent) {
        WorkModule::on_flag(agent.module_accessor, *FIGHTER_INSTANCE_WORK_ID_FLAG_REVERSE_LR_FINISH_CAMERA_THROW_ORBIT);
        macros::CHECK_FINISH_CAMERA(agent, 20, 4);
    }
    release(agent, 18.0, true);
}
unsafe extern "C" fn effect_throwb(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 15.0);
    if macros::is_excute(agent) {
        macros::FOOT_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), -8, 0, 0, 0, 180, 0, 0.7, 0, 0, 0, 0, 0, 0, false);
    }
    frame(agent.lua_state_agent, 19.0);
    if macros::is_excute(agent) {
        macros::EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("throw"), 0, 0, 0, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
    }
}
unsafe extern "C" fn sound_throwb(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 14.0);
    if macros::is_excute(agent) {
        macros::PLAY_SE(agent, Hash40::new("se_ganon_swing_l"));
    }
    frame(agent.lua_state_agent, 16.0);
    if macros::is_excute(agent) {
        macros::PLAY_SE(agent, Hash40::new("se_common_throw_02"));
        macros::PLAY_SEQUENCE(agent, Hash40::new("seq_ganon_rnd_attack"));
    }
}
unsafe extern "C" fn expression_throwb(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE, *SLOPE_STATUS_LR);
    }
    frame(agent.lua_state_agent, 18.0);
    if macros::is_excute(agent) {
        macros::QUAKE(agent, *CAMERA_QUAKE_KIND_M);
        ControlModule::set_rumble(agent.module_accessor, Hash40::new("rbkind_attackm"), 0, false, 0x50000000);
    }
}

pub fn install(agent: &mut Agent) {
    agent
        .acmd("game_throwf", game_throwf, Low)
        .acmd("effect_throwf", effect_throwf, Low)
        .acmd("sound_throwf", sound_throwf, Low)
        .acmd("expression_throwf", expression_throwf, Low)
        .acmd("game_throwhi", game_throwhi, Low)
        .acmd("effect_throwhi", effect_throwhi, Low)
        .acmd("sound_throwhi", sound_throwhi, Low)
        .acmd("expression_throwhi", expression_throwhi, Low)
        .acmd("game_throwlw", game_throwlw, Low)
        .acmd("effect_throwlw", effect_throwlw, Low)
        .acmd("sound_throwlw", sound_throwlw, Low)
        .acmd("expression_throwlw", expression_throwlw, Low)
        .acmd("game_throwb", game_throwb, Low)
        .acmd("effect_throwb", effect_throwb, Low)
        .acmd("sound_throwb", sound_throwb, Low)
        .acmd("expression_throwb", expression_throwb, Low);
}
