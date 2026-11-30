//! Specials. GROUND side-B = Unholy Veil (MK11): a long wind-up, then a lunge forward that grabs the opponent's
//! face, lifts them overhead and slams them. It rides on Ganon's own Flame Choke statuses (they move him by the
//! motion's Trans, flag 0x4, and handle the grab / victim); only the move scripts change.
//!
//! Ground (motion frames, from hit_probe.py on d01specialsstart / d01specials):
//!   start: MK11 Miss, +27 travel (add_travel 31:48 -> 50 units), the whole travel squeezed into f31-42 (a fast
//!          snap). Catch boxes f32-46 (the whole snap, so he can't fly
//!          through the opponent; the hand reaches 37-44). Super armor for ONE hit from f1 until the catch ends.
//!   hit:   MK11 Hit raw, retime.py 0:24=2.0,24:96=1.35 (grab + pull quicker, rise at the v2 pace), lift_rise 1.8,
//!          end faded into the stance 54:65 (66 f): rises with the victim overhead 13-32 (~55 up), slams 36-41.
//!          Release f41.
//! VICTIM LIMIT: the grabbed opponent plays its own capture motion made for Ganon's timing (48 f) and BREAKS FREE
//!   when it ends; then our status ends too (no slam). victim.rs holds that motion short of its end.
//! Air: Ganon's own air Flame Choke runs (the whip is the air side-B, whip.rs); only its purple-flame effects are
//!   swapped for dust.
//! Release: the victim's Flame Choke status ignores knockback, so victim.rs (Spawn's side) runs its capture
//!   motion to the end as Spawn lets go; the game then applies the throw's own knockback, so the ATTACK_ABS throw
//!   carries the real values (14 dmg, 80 deg, 80 KBG / 80 BKB).
//! Victim side (victim.rs v2: NO hooks - Spawn's own per-frame code drives the held opponent's capture
//!   motion): held short of its end (no break free), then run to its end on release so it launches like a normal
//!   throw (the Flame Choke statuses otherwise force a meteor knockdown). So the ATTACK_ABS throw values below are the real knockback.
//! The axe is away from the catch on (axe.rs AXELESS_MOTIONS).
//! Projectile blocking (3 projectiles): not done yet.
//! Effects: none of Ganon's purple flames; common dust only.
use smash::{app::{lua_bind::*, sv_animcmd::*}, hash40, lib::lua_const::*, lua2cpp::*, phx::*};
use smash_script::*;
use smashline::{Priority::*, *};

/// Damage % when the armored start began, and whether the armor is still unused, per player.
static mut ARMOR_DMG: [f32; 8] = [0.0; 8];
static mut ARMOR_ON: [bool; 8] = [false; 8];
static mut LAST_MOT: [u64; 8] = [0; 8];
/// shield cancels the lunge before the snap: the snap travel + catch boxes start at f31 / f32
const SHIELD_CANCEL_END: f32 = 31.0;

unsafe extern "C" fn no_effect(_agent: &mut L2CAgentBase) {}

// ---------------------------------------------------------------- ground start (lunge + catch)
unsafe extern "C" fn game_specialsstart(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::ATTACK_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_CATCH, 0, 4.0, 0, 10, 0, 100, 0.0, 1.0, *ATTACK_LR_CHECK_F, 0.0, true, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_NONE);
    }
    frame(agent.lua_state_agent, 1.0);
    if macros::is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_ALWAYS, 0);
    }
    frame(agent.lua_state_agent, 31.0);
    if macros::is_excute(agent) {
        FighterAreaModuleImpl::enable_fix_jostle_area_xy(agent.module_accessor, 6.8, 6.7, 7.5, 3.8);
    }
    frame(agent.lua_state_agent, 32.0);
    if macros::is_excute(agent) {
        // the hand reaches ~9-11 ahead of "top" at face height; boxes reach down to small fighters too
        macros::CATCH(agent, 0, Hash40::new("top"), 5.5, 0.0, 9.5, 9.0, None, None, None, *FIGHTER_STATUS_KIND_CATCHED_GANON, *COLLISION_SITUATION_MASK_G);
        macros::CATCH(agent, 1, Hash40::new("top"), 2.0, 0.0, 12.0, 9.0, None, None, None, *FIGHTER_STATUS_KIND_CATCHED_GANON, *COLLISION_SITUATION_MASK_GA);
    }
    frame(agent.lua_state_agent, 47.0);
    if macros::is_excute(agent) {
        grab!(agent, *MA_MSC_CMD_GRAB_CLEAR_ALL);
        AttackModule::clear_all(agent.module_accessor);
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
    }
    frame(agent.lua_state_agent, 50.0);
    if macros::is_excute(agent) {
        FighterAreaModuleImpl::enable_fix_jostle_area_xy(agent.module_accessor, 7.0, 7.0, 7.5, 7.5);
    }
}

unsafe extern "C" fn effect_specialsstart(agent: &mut L2CAgentBase) {
    // wind-up: green fire all over his body until the snap = bodyfire.rs
    frame(agent.lua_state_agent, 31.0);
    if macros::is_excute(agent) {
        // green flash on the grabbing hand as he snaps forward
        macros::EFFECT_FOLLOW(agent, Hash40::new("ganon_engokua_flash"), Hash40::new("handr"), 0, 0, 0, 0, 0, 0, 0.8, true);
        macros::LAST_EFFECT_SET_COLOR(agent, crate::fx::GREEN.0, crate::fx::GREEN.1, crate::fx::GREEN.2);
    }
    frame(agent.lua_state_agent, 34.0);
    if macros::is_excute(agent) {
        macros::LANDING_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    for _ in 0..4 {
        wait(agent.lua_state_agent, 3.0);
        if macros::is_excute(agent) {
            macros::FOOT_EFFECT(agent, Hash40::new("sys_run_smoke"), Hash40::new("top"), 2, 0, 0, 0, 0, 0, 1, 2, 0, 4, 0, 0, 0, false);
        }
    }
}

unsafe extern "C" fn sound_specialsstart(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 4.0);
    if macros::is_excute(agent) {
        macros::PLAY_SE(agent, Hash40::new("se_ganon_special_s01"));
    }
    frame(agent.lua_state_agent, 8.0);
    if macros::is_excute(agent) {
        macros::PLAY_SE(agent, Hash40::new("se_ganon_special_n01"));   // dark energy building with the glow
    }
    frame(agent.lua_state_agent, 29.0);
    if macros::is_excute(agent) {
        macros::PLAY_SE(agent, Hash40::new("se_common_smash_start"));  // the flash before the lunge
    }
    frame(agent.lua_state_agent, 34.0);
    if macros::is_excute(agent) {
        macros::STOP_SE(agent, Hash40::new("se_ganon_special_s01"));
        macros::PLAY_SE(agent, Hash40::new("se_ganon_special_s02"));
    }
    frame(agent.lua_state_agent, 50.0);
    if macros::is_excute(agent) {
        macros::PLAY_SE(agent, Hash40::new("se_ganon_step_right_m"));
    }
    frame(agent.lua_state_agent, 55.0);
    if macros::is_excute(agent) {
        macros::PLAY_SE(agent, Hash40::new("se_ganon_step_left_m"));
    }
}

unsafe extern "C" fn expression_specialsstart(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE, *SLOPE_STATUS_LR);
    }
    frame(agent.lua_state_agent, 34.0);
    if macros::is_excute(agent) {
        ControlModule::set_rumble(agent.module_accessor, Hash40::new("rbkind_nohitll"), 0, false, 0x50000000);
    }
}

// ---------------------------------------------------------------- ground hit (lift + slam)
unsafe extern "C" fn game_specials(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::ATTACK_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_THROW, 0, 14.0, 80, 80, 0, 80, 0.0, 1.0, *ATTACK_LR_CHECK_F, 0.0, true, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_NONE);
        macros::ATTACK_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_CATCH, 0, 4.0, 0, 10, 0, 100, 0.0, 1.0, *ATTACK_LR_CHECK_F, 0.0, true, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_NONE);
    }
    frame(agent.lua_state_agent, 17.0);
    if macros::is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_ALWAYS, 0);
    }
    // release: the slam lands on f41 (Spawn's feet and the Throw bone reach the floor together, hit_probe.py) and
    // his impact pose holds f41-47; the victim is kept pinned for that beat and launched on f46 (was f42 = one
    // frame after touchdown: read as being launched before Spawn hit the ground)
    frame(agent.lua_state_agent, 46.0);
    if macros::is_excute(agent) {
        let target_object = WorkModule::get_int64(agent.module_accessor, *FIGHTER_STATUS_THROW_WORK_INT_TARGET_OBJECT);
        let target_hit_group = WorkModule::get_int64(agent.module_accessor, *FIGHTER_STATUS_THROW_WORK_INT_TARGET_HIT_GROUP);
        let target_hit_no = WorkModule::get_int64(agent.module_accessor, *FIGHTER_STATUS_THROW_WORK_INT_TARGET_HIT_NO);
        macros::ATK_HIT_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_THROW, Hash40::new("throw"), target_object, target_hit_group, target_hit_no);
        crate::victim::mark_released(agent.module_accessor, target_object as u32);
    }
    frame(agent.lua_state_agent, 48.0);
    if macros::is_excute(agent) {
        WorkModule::on_flag(agent.module_accessor, *FIGHTER_GANON_STATUS_WORK_ID_FLAG_EXPLOSION_SET_FALL);
    }
    frame(agent.lua_state_agent, 49.0);
    if macros::is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
    }
}

unsafe extern "C" fn effect_specials(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::EFFECT_FLW_POS(agent, Hash40::new("sys_catch"), Hash40::new("throw"), 0, 0, 0, 0, 0, 0, 1, true);
        macros::EFFECT_FOLLOW(agent, Hash40::new("ganon_engokua_catch"), Hash40::new("throw"), 0, 0, 0, 0, 0, 0, 0.8, true);
        macros::LAST_EFFECT_SET_COLOR(agent, crate::fx::GREEN.0, crate::fx::GREEN.1, crate::fx::GREEN.2);
    }
    frame(agent.lua_state_agent, 41.0);
    if macros::is_excute(agent) {
        macros::EFFECT_OFF_KIND(agent, Hash40::new("ganon_engokua_catch"), false, true);
        macros::LANDING_EFFECT(agent, Hash40::new("sys_crown"), Hash40::new("top"), 0, 0, 3, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, false);
    }
    crate::fx::burst(agent, "throw", 0.0, 0.0, 0.0, 0.55);   // green hellfire on the slammed opponent
}

unsafe extern "C" fn sound_specials(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 4.0);
    if macros::is_excute(agent) {
        macros::STOP_SE(agent, Hash40::new("se_ganon_special_s02"));
        macros::PLAY_SE(agent, Hash40::new("se_ganon_special_s03"));
    }
    frame(agent.lua_state_agent, 8.0);
    if macros::is_excute(agent) {
        macros::PLAY_SE(agent, Hash40::new("vc_ganon_special_s01"));   // SC2 "Suffer!"
    }
    frame(agent.lua_state_agent, 41.0);
    if macros::is_excute(agent) {
        macros::PLAY_SE(agent, Hash40::new("se_ganon_special_n02"));
    }
}

unsafe extern "C" fn expression_specials(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        ControlModule::set_rumble(agent.module_accessor, Hash40::new("rbkind_attackm"), 0, false, 0x50000000);
        slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE, *SLOPE_STATUS_LR);
    }
    frame(agent.lua_state_agent, 41.0);
    if macros::is_excute(agent) {
        macros::QUAKE(agent, *CAMERA_QUAKE_KIND_L);
        ControlModule::set_rumble(agent.module_accessor, Hash40::new("rbkind_explosionm"), 0, false, 0x50000000);
    }
}

// ---------------------------------------------------------------- air: Ganon's air Flame Choke, effects only
unsafe extern "C" fn effect_specialairsstart(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 16.0);
    if macros::is_excute(agent) {
        macros::EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_specialairscatch(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::EFFECT_FLW_POS(agent, Hash40::new("sys_catch"), Hash40::new("throw"), 0, 0, 0, 0, 0, 0, 1, true);
    }
}

unsafe extern "C" fn effect_specialairs(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 1.0);
    if macros::is_excute(agent) {
        macros::LANDING_EFFECT(agent, Hash40::new("sys_crown"), Hash40::new("top"), 0, 0, 3, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, false);
    }
}

// ---------------------------------------------------------------- one-hit armor
/// The start script turns super armor on at f1; the first hit that raises his damage % uses it up.
unsafe extern "C" fn armor_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let e = WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize % 8;
    let mot = MotionModule::motion_kind(boma);
    let dmg = DamageModule::damage(boma, 0);
    if mot == hash40("special_s_start") {
        if LAST_MOT[e] != mot {
            ARMOR_DMG[e] = dmg;
            ARMOR_ON[e] = true;
        } else if ARMOR_ON[e] && dmg > ARMOR_DMG[e] + 0.01 {
            ARMOR_ON[e] = false;
            DamageModule::reset_no_reaction_mode_status(boma);
        }
        // shield cancel: shield press any time before the snap (catch boxes from f32) -> shield
        let f = MotionModule::frame(boma);
        if LAST_MOT[e] == mot && f >= 1.0 && f < SHIELD_CANCEL_END
            && StatusModule::situation_kind(boma) == *SITUATION_KIND_GROUND
            && !StopModule::is_stop(boma)
            && ControlModule::check_button_trigger(boma, *CONTROL_PAD_BUTTON_GUARD)
        {
            if ARMOR_ON[e] {
                ARMOR_ON[e] = false;
                DamageModule::reset_no_reaction_mode_status(boma);
            }
            LAST_MOT[e] = 0;
            fighter.change_status(FIGHTER_STATUS_KIND_GUARD_ON.into(), true.into());
            return;
        }
    } else if ARMOR_ON[e] {
        // left the start (caught someone, or was grabbed / KO'd): the next status sets its own reaction mode
        ARMOR_ON[e] = false;
    }
    LAST_MOT[e] = mot;
}

pub fn install(agent: &mut Agent) {
    agent
        .acmd("game_specialsstart", game_specialsstart, Low)
        .acmd("effect_specialsstart", effect_specialsstart, Low)
        .acmd("sound_specialsstart", sound_specialsstart, Low)
        .acmd("expression_specialsstart", expression_specialsstart, Low)
        .acmd("game_specials", game_specials, Low)
        .acmd("effect_specials", effect_specials, Low)
        .acmd("sound_specials", sound_specials, Low)
        .acmd("expression_specials", expression_specials, Low)
        // air: Ganon's own air Flame Choke logic runs; only its purple-flame effects are swapped for dust
        .acmd("effect_specialairsstart", effect_specialairsstart, Low)
        .acmd("effect_specialairscatch", effect_specialairscatch, Low)
        .acmd("effect_specialairsfall", no_effect, Low)
        .acmd("effect_specialairs", effect_specialairs, Low)
        .on_line(Main, armor_frame);
}
