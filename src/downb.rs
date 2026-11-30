//! Down-B (v12): GROUND = MK11's Heaven and Hell finisher as a grounded rising multi-hit:
//! the leap (left arm swinging up) carries the opponent up with five light autolink hits, then the punch down
//! launches them; a small shockwave where the fist hits the floor. Grounded (the rise is only in the animation),
//! a small step forward on Trans (tools/smash/downb_rise.py: MK11 drift x0.34 = 8 units), stops at ledges. No grab
//! (v1-v10 were the Angel of Death command grab on Ganon's Flame Choke statuses: replaced).
//! AIR = MK11 down-punch: short wind-up with a stall, then straight down fast with the fist out (meteor), a small
//!   explosion on landing (special_air_lw_end). Helpless after 45 frames of falling with no ground.
//! Tap and hold do the same. Axe gone in both (MK11 moves, axe.rs AXELESS_MOTIONS).
use smash::{app::{lua_bind::*, sv_animcmd::*, *}, hash40, lib::{lua_const::*, L2CValue}, lua2cpp::*, phx::*};
use smash_script::*;
use smashline::{Priority::*, *};
use crate::normals::{atk, at, clear, line, H};

static mut DIVE: [i32; 8] = [0; 8];

const DIVE_SPEED: f32 = 4.2;
const DIVE_MAX: i32 = 45;
const WINDUP_END: f32 = 10.0;
/// falling loop of special_air_lw (aod_mk11.py): frames 10..17, MK11's fist-raised fall ping-pong
const LOOP_END: f32 = 17.0;

unsafe fn entry(boma: *mut BattleObjectModuleAccessor) -> usize {
    WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize % 8
}

// ---------------------------------------------------------------- status SPECIAL_LW (ground rise / air dive)
unsafe extern "C" fn special_lw_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    DIVE[entry(boma)] = 0;
    if StatusModule::situation_kind(boma) == *SITUATION_KIND_AIR {
        KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_FALL);
        // stall during the wind-up
        sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, 0.0);
        sv_kinetic_energy!(set_limit_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, 0.3);
        sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_CONTROL, 0.0, 0.0);
        MotionModule::change_motion(boma, Hash40::new("special_air_lw"), 0.0, 1.0, false, 0.0, false, false);
        return fighter.sub_shift_status_main(L2CValue::Ptr(air_loop as *const () as _));
    }
    // grounded: moved by the motion's Trans (motion_list flag 0x4), never off a ledge
    KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_MOTION);
    GroundModule::correct(boma, GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND_CLIFF_STOP));
    MotionModule::change_motion(boma, Hash40::new("special_lw"), 0.0, 1.0, false, 0.0, false, false);
    fighter.sub_shift_status_main(L2CValue::Ptr(ground_loop as *const () as _))
}

unsafe extern "C" fn ground_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    if StatusModule::situation_kind(boma) == *SITUATION_KIND_AIR {
        fighter.change_status(FIGHTER_STATUS_KIND_FALL.into(), false.into());
        return 1.into();
    }
    if MotionModule::is_end(boma) {
        fighter.change_status(FIGHTER_STATUS_KIND_WAIT.into(), false.into());
        return 1.into();
    }
    0.into()
}

unsafe extern "C" fn air_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let e = entry(boma);
    let mot = MotionModule::motion_kind(boma);
    if mot == hash40("special_air_lw_end") {
        if MotionModule::is_end(boma) {
            fighter.change_status(FIGHTER_STATUS_KIND_WAIT.into(), false.into());
            return 1.into();
        }
        return 0.into();
    }
    if StatusModule::situation_kind(boma) == *SITUATION_KIND_GROUND {
        // landing: impact + small explosion (game_specialairlwend), then the recovery
        AttackModule::clear_all(boma);
        StatusModule::set_situation_kind(boma, SituationKind(*SITUATION_KIND_GROUND), true);
        GroundModule::correct(boma, GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND));
        KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_GROUND_STOP);
        MotionModule::change_motion(boma, Hash40::new("special_air_lw_end"), 0.0, 1.0, false, 0.0, false, false);
        return 0.into();
    }
    if MotionModule::frame(boma) >= WINDUP_END {
        // the plunge: pose held, straight down fast
        if MotionModule::frame(boma) >= LOOP_END {
            MotionModule::set_frame(boma, WINDUP_END, true);
        }
        if DIVE[e] == 0 {
            KineticModule::unable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_CONTROL);
            sv_kinetic_energy!(set_limit_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, DIVE_SPEED);
        }
        sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, -DIVE_SPEED);
        DIVE[e] += 1;
        if DIVE[e] > DIVE_MAX {
            AttackModule::clear_all(boma);
            fighter.change_status(FIGHTER_STATUS_KIND_FALL_SPECIAL.into(), false.into());
            return 1.into();
        }
    }
    0.into()
}

unsafe extern "C" fn special_lw_exec(_fighter: &mut L2CFighterCommon) -> L2CValue {
    0.into()
}

// ---------------------------------------------------------------- scripts
/// v12 (rise a bit more, a bit slower, hitstop on the multi-hit, carry more consistent). hit_probe of
/// d03speciallw (59 f, top space): hip y 11 (f5) -> 40 (f17), left hand y 13 (f6) -> 48 (f16) at z 0-9. Punch:
/// right fist y 45 (f22) -> 33 (f24) -> 13 (f26) -> floor f27 (z -3 -> 8). Rise hits every 3 frames, 2 active:
/// each capsule reaches from where the previous hit pulled the victim (its centre; autolink 367) up to the rising
/// arm, so the next hit always overlaps them (v11's short separate capsules let some hits miss).
const RISE: [(f32, f32, f32, f32, f32); 5] = [
    // frame, y, z, y2, z2
    (5.0, 4.0, 8.0, 16.0, 8.0),
    (8.0, 8.0, 7.0, 24.0, 7.0),
    (11.0, 15.0, 6.0, 38.0, 6.0),
    (14.0, 24.0, 5.0, 46.0, 5.0),
    (17.0, 32.0, 5.0, 48.0, 5.0),
];
const IMPACT: f32 = 27.0;

unsafe extern "C" fn game_speciallw(agent: &mut L2CAgentBase) {
    for (f, y, z, y2, z2) in RISE {
        at(agent, f);
        if macros::is_excute(agent) {
            let h = H { dmg: 1.6, ang: 367, kbg: 100, fkb: 30, bkb: 0, lag: 1.0, attr: "collision_attr_normal",
                        lvl: *ATTACK_SOUND_LEVEL_S, snd: *COLLISION_SOUND_ATTR_PUNCH, reg: *ATTACK_REGION_PUNCH,
                        lr: *ATTACK_LR_CHECK_POS };
            line(agent, 0, h, 6.5, y, z, y2, z2);
        }
        at(agent, f + 2.0);
        clear(agent);
    }
    at(agent, 22.0);
    if macros::is_excute(agent) {
        let h = H { dmg: 10.0, ang: 45, kbg: 90, fkb: 0, bkb: 55, lag: 1.2, attr: "collision_attr_normal",
                    lvl: *ATTACK_SOUND_LEVEL_L, snd: *COLLISION_SOUND_ATTR_PUNCH, reg: *ATTACK_REGION_PUNCH,
                    lr: *ATTACK_LR_CHECK_POS };
        line(agent, 0, h, 7.0, 46.0, 3.0, 10.0, 8.0);
    }
    at(agent, IMPACT);
    if macros::is_excute(agent) {
        AttackModule::clear_all(agent.module_accessor);
        let h = H { dmg: 8.0, ang: 60, kbg: 85, fkb: 0, bkb: 50, lag: 1.0, attr: "collision_attr_normal",
                    lvl: *ATTACK_SOUND_LEVEL_M, snd: *COLLISION_SOUND_ATTR_PUNCH, reg: *ATTACK_REGION_PUNCH,
                    lr: *ATTACK_LR_CHECK_POS };
        line(agent, 0, h, 5.5, 3.0, 2.0, 3.0, 14.0);
    }
    at(agent, IMPACT + 2.0);
    clear(agent);
}

unsafe extern "C" fn expression_speciallw(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, IMPACT);
    if macros::is_excute(agent) {
        ControlModule::set_rumble(agent.module_accessor, Hash40::new("rbkind_attackm"), 0, false, 0x50000000);
    }
}

/// air: he drops body / feet first (the fist is raised for the landing punch): meteor below him from the end of
/// the wind-up until the landing (the hitboxes stay while the fall loop replays frames 10-17)
unsafe extern "C" fn game_specialairlw(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, WINDUP_END);
    if macros::is_excute(agent) {
        let h = H { dmg: 10.0, ang: 270, kbg: 70, fkb: 0, bkb: 30, lag: 1.0, attr: "collision_attr_normal",
                    lvl: *ATTACK_SOUND_LEVEL_M, snd: *COLLISION_SOUND_ATTR_KICK, reg: *ATTACK_REGION_BODY,
                    lr: *ATTACK_LR_CHECK_POS };
        atk(agent, 0, "top", h, 5.5, 0.0, 2.0, 1.0);
        let body = H { dmg: 7.0, ang: 280, kbg: 60, fkb: 0, bkb: 30, lag: 1.0, attr: "collision_attr_normal",
                       lvl: *ATTACK_SOUND_LEVEL_M, snd: *COLLISION_SOUND_ATTR_PUNCH, reg: *ATTACK_REGION_BODY,
                       lr: *ATTACK_LR_CHECK_POS };
        atk(agent, 1, "top", body, 5.0, 0.0, 10.0, 1.0);
    }
}

/// landing: the fist swings down (f0-3), a small explosion round its impact (f3-5)
unsafe extern "C" fn game_specialairlwend(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 3.0);
    if macros::is_excute(agent) {
        let h = H { dmg: 7.0, ang: 70, kbg: 70, fkb: 0, bkb: 50, lag: 1.0, attr: "collision_attr_fire",
                    lvl: *ATTACK_SOUND_LEVEL_M, snd: *COLLISION_SOUND_ATTR_FIRE, reg: *ATTACK_REGION_BOMB,
                    lr: *ATTACK_LR_CHECK_POS };
        atk(agent, 0, "top", h, 9.0, 0.0, 4.0, 8.0);
    }
    frame(agent.lua_state_agent, 6.0);
    if macros::is_excute(agent) {
        AttackModule::clear_all(agent.module_accessor);
    }
}

unsafe extern "C" fn no_script(_agent: &mut L2CAgentBase) {}

pub fn install(agent: &mut Agent) {
    agent
        .status(Main, *FIGHTER_STATUS_KIND_SPECIAL_LW, special_lw_main)
        .status(Exec, *FIGHTER_STATUS_KIND_SPECIAL_LW, special_lw_exec)
        .acmd("game_speciallw", game_speciallw, Low)
        .acmd("effect_speciallw", crate::fx2::effect_speciallw, Low)
        .acmd("sound_speciallw", crate::fx2::sound_speciallw, Low)
        .acmd("expression_speciallw", expression_speciallw, Low)
        // Ganon's Wizard's Foot expression scripts (rumble / camera shake) must not run on the air motions
        .acmd("expression_specialairlw", no_script, Low)
        .acmd("expression_specialairlwend", no_script, Low)
        .acmd("game_specialairlw", game_specialairlw, Low)
        .acmd("effect_specialairlw", crate::fx2::effect_specialairlw, Low)
        .acmd("sound_specialairlw", crate::fx2::sound_specialairlw, Low)
        .acmd("game_specialairlwend", game_specialairlwend, Low)
        .acmd("effect_specialairlwend", crate::fx2::effect_specialairlwend, Low)
        .acmd("sound_specialairlwend", crate::fx2::sound_specialairlwend, Low);
}
