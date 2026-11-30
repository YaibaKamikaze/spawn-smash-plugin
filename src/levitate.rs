//! Up-B: Levitate (SC2).
//! GROUND: SC2 levitation (tools/smash/lv_build.py: SC2 m91 rise, m92 float, m93 cancel; the float lifted to half
//!   SC2's height). Grounded the whole time (the float is only in the animation), stops at ledges. While floating:
//!   stick left / right drifts; attack = a levitation attack by stick direction (neutral Heaven and Hell LV A,
//!   side Sigil of Hellspawn LV B, up Demonic Realm LV B+K, down Shadow Stalker Dive LV 2A); special = levitation
//!   Necro Blast (back to the float after it), down + special = Retribution Overdrive LV K; shield = levitation
//!   cancel. 5 seconds, then the cancel. The attacks end on the ground (-> WAIT).
//! AIR: free flight (decloned Dark Samus style) for 4 seconds: the stick flies him in any direction (STOP energy, as
//!   directional air dodges), aerials usable (the flight resumes after each), ledges grabbed; then freefall.
//! A smash attack that HITS can be cancelled into the ground levitation by holding jump (his unique mechanic).
use smash::{app::{lua_bind::*, *}, hash40, lib::{lua_const::*, L2CValue}, lua2cpp::*, phx::*};
use smash_script::*;
use smashline::{Priority::*, *};
use crate::normals::{at, axe, axe_h, clear, kick_h, leg, line, se};

const GROUND_TIME: i32 = 300;   // 5 s
const FLY_TIME: i32 = 240;      // 4 s (v1 7 s was too long)
const DRIFT: f32 = 0.8;          // v2 (a bit faster; v1 0.55)
const FLY_X: f32 = 1.1;
const FLY_Y: f32 = 1.0;
/// how fast the flight speed follows the stick (per frame)
const FLY_EASE: f32 = 0.25;
const DEAD: f32 = 0.2;
/// s04lvspecialn: the hands thrust down-forward at f16, at (y, z) = (27.5, 10) with LIFT 0.8 (hit_probe.py; v2 25)
const NECRO_SHOT: f32 = 16.0;
const NECRO_HAND: (f32, f32) = (27.0, 10.0);

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Off,
    Ground,
    Fly,
}
static mut MODE: [Mode; 8] = [Mode::Off; 8];
static mut TIME: [i32; 8] = [0; 8];
static mut VEL: [(f32, f32); 8] = [(0.0, 0.0); 8];
static mut SHOT: [bool; 8] = [false; 8];
/// status the flight energy was last set up in (re-set on every new status)
static mut FLY_ST: [i32; 8] = [-1; 8];
/// Levitation sound (an ongoing hum): se_ganon_special_h02 = a seamless 1 s
/// loop (tools/smash/hum_synth.py), retriggered every 60 frames, stopped the frame levitation ends. The visual is
/// bodyfire.rs (green fire all over his body; an earlier glow / sparkles / floor ring was dropped).
static mut HUM_T: [i32; 8] = [-1; 8];
/// H05 (Ganon's Dark Dive only, never played for Spawn). v1 used H02 = Ganon's GRAB sound (Catch / CatchDash /
/// CatchTurn play and stop it) -> the hum played on every grab
const HUM: &str = "se_ganon_special_h05";

pub unsafe fn active(boma: *mut BattleObjectModuleAccessor) -> bool {
    MODE[entry(boma)] != Mode::Off
}

/// motion frame where each grounded levitation finisher has landed (its hit on the ground) / the exit touched down:
/// the levitation's fire and hum stop there (they used to run until the attack's end)
const LANDED: [(&str, f32); 6] = [("lv_attack_n", 15.0), ("lv_attack_s", 14.0), ("lv_attack_hi", 20.0),
                                  ("lv_attack_lw", 18.0), ("lv_special_lw", 19.0), ("lv_exit", 20.0)];

/// levitation effects / hum on: levitating, and not past a finisher's landing
pub unsafe fn active_fx(boma: *mut BattleObjectModuleAccessor) -> bool {
    if !active(boma) {
        return false;
    }
    let m = MotionModule::motion_kind(boma);
    let f = MotionModule::frame(boma);
    !LANDED.iter().any(|&(name, land)| m == hash40(name) && f >= land)
}

unsafe fn aura(boma: *mut BattleObjectModuleAccessor, on: bool) {
    let e = entry(boma);
    if !on {
        if HUM_T[e] >= 0 {
            SoundModule::stop_se(boma, Hash40::new(HUM), 0);
            HUM_T[e] = -1;
        }
        return;
    }
    if HUM_T[e] <= 0 {
        SoundModule::play_se(boma, Hash40::new(HUM), true, false, false, false, enSEType(0));
        HUM_T[e] = 60;
    }
    HUM_T[e] -= 1;
}

/// the flight was cancelled with an air dodge: freefall once the air dodge ends
static mut DODGED: [bool; 8] = [false; 8];

const ATTACKS: [&str; 6] = ["lv_attack_n", "lv_attack_s", "lv_attack_hi", "lv_attack_lw", "lv_special_lw", "lv_exit"];

unsafe fn entry(boma: *mut BattleObjectModuleAccessor) -> usize {
    WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize % 8
}

unsafe fn stick(boma: *mut BattleObjectModuleAccessor) -> (f32, f32) {
    let dz = |v: f32| if v.abs() < DEAD { 0.0 } else { v };
    (dz(ControlModule::get_stick_x(boma)), dz(ControlModule::get_stick_y(boma)))
}

/// Levitation attacks play slower (at full speed they looked too quick and choppy); the game interpolates
/// between keyframes, and the hit windows (motion frames) stay in sync. 0.75 was a bit too slow.
const LV_ATTACK_RATE: f32 = 0.85;

unsafe fn mot(boma: *mut BattleObjectModuleAccessor, name: &str) {
    let rate = if name.starts_with("lv_attack") || name.starts_with("lv_special") { LV_ATTACK_RATE } else { 1.0 };
    MotionModule::change_motion(boma, Hash40::new(name), 0.0, rate, false, 0.0, false, false);
}

// ---------------------------------------------------------------- status SPECIAL_HI
unsafe extern "C" fn special_hi_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let air = StatusModule::situation_kind(boma) == *SITUATION_KIND_AIR;
    StatusModule::init_settings(
        boma,
        SituationKind(*SITUATION_KIND_NONE),
        *FIGHTER_KINETIC_TYPE_UNIQ,
        if air { *GROUND_CORRECT_KIND_AIR } else { *GROUND_CORRECT_KIND_GROUND_CLIFF_STOP } as u32,
        GroundCliffCheckKind(if air { *GROUND_CLIFF_CHECK_KIND_ON_DROP_BOTH_SIDES } else { *GROUND_CLIFF_CHECK_KIND_NONE }),
        true,
        *FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_FLAG,
        *FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_INT,
        *FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_FLOAT,
        0,
    );
    FighterStatusModuleImpl::set_fighter_status_data(boma, false, *FIGHTER_TREADED_KIND_NO_REAC, false, false, false,
                                                     *FIGHTER_LOG_MASK_FLAG_ACTION_CATEGORY_KEEP as u64, 0, 0, 0);
    0.into()
}

unsafe extern "C" fn special_hi_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let e = entry(boma);
    if StatusModule::situation_kind(boma) == *SITUATION_KIND_AIR {
        FLY_ST[e] = -1;
        if MODE[e] != Mode::Fly {
            // a new flight (MODE is already Fly when coming back from an aerial)
            MODE[e] = Mode::Fly;
            TIME[e] = FLY_TIME;
            VEL[e] = (KineticModule::get_sum_speed_x(boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN),
                      KineticModule::get_sum_speed_y(boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN).max(0.0));
        }
        KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_FALL);
        fly_energy(fighter);
        WorkModule::enable_transition_term(boma, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_ATTACK_AIR);
        mot(boma, "lv_fly");
        return fighter.sub_shift_status_main(L2CValue::Ptr(fly_loop as *const () as _));
    }
    MODE[e] = Mode::Ground;
    TIME[e] = GROUND_TIME;
    SHOT[e] = false;
    KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_GROUND_STOP);
    GroundModule::correct(boma, GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND_CLIFF_STOP));
    mot(boma, "lv_start");
    fighter.sub_shift_status_main(L2CValue::Ptr(ground_loop as *const () as _))
}

unsafe extern "C" fn special_hi_exec(_fighter: &mut L2CFighterCommon) -> L2CValue {
    0.into()
}

unsafe extern "C" fn special_hi_end(_fighter: &mut L2CFighterCommon) -> L2CValue {
    0.into()
}

// ---------------------------------------------------------------- ground levitation
unsafe fn to_float(boma: *mut BattleObjectModuleAccessor) {
    KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_GROUND_STOP);
    mot(boma, "lv_float");
}

unsafe fn start(fighter: &mut L2CFighterCommon, name: &str, by_motion: bool) {
    let boma = fighter.module_accessor;
    if by_motion {
        // the attacks travel on Trans (motion_list flag 0x4); CLIFF_STOP keeps him on the stage
        KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_MOTION);
    } else {
        KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_GROUND_STOP);
        sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.0, 0.0);
    }
    GroundModule::correct(boma, GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND_CLIFF_STOP));
    mot(boma, name);
}

unsafe extern "C" fn ground_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let e = entry(boma);
    if StatusModule::situation_kind(boma) == *SITUATION_KIND_AIR {
        MODE[e] = Mode::Off;
        fighter.change_status(FIGHTER_STATUS_KIND_FALL.into(), false.into());
        return 1.into();
    }
    TIME[e] -= 1;
    let m = MotionModule::motion_kind(boma);
    if m == hash40("lv_start") {
        if MotionModule::is_end(boma) {
            to_float(boma);
        }
        return 0.into();
    }
    if m == hash40("lv_float") {
        let (sx, sy) = stick(boma);
        let lr = PostureModule::lr(boma);
        sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_STOP, sx * DRIFT, 0.0);
        if TIME[e] <= 0 || ControlModule::check_button_trigger(boma, *CONTROL_PAD_BUTTON_GUARD) {
            start(fighter, "lv_exit", false);
            return 0.into();
        }
        if ControlModule::check_button_trigger(boma, *CONTROL_PAD_BUTTON_ATTACK) {
            let fwd = sx * lr;
            let name = if sy > 0.5 {
                "lv_attack_hi"
            } else if sy < -0.5 {
                "lv_attack_lw"
            } else if fwd.abs() > 0.5 {
                if fwd < 0.0 {
                    PostureModule::reverse_lr(boma);
                    PostureModule::update_rot_y_lr(boma);
                }
                "lv_attack_s"
            } else {
                "lv_attack_n"
            };
            start(fighter, name, true);
            return 0.into();
        }
        if ControlModule::check_button_trigger(boma, *CONTROL_PAD_BUTTON_SPECIAL) {
            if sy < -0.5 {
                start(fighter, "lv_special_lw", true);
            } else {
                SHOT[e] = false;
                start(fighter, "lv_special_n", false);
            }
        }
        return 0.into();
    }
    if m == hash40("lv_special_n") {
        if !SHOT[e] && MotionModule::frame(boma) >= NECRO_SHOT {
            SHOT[e] = true;
            crate::necro::fire(boma, NECRO_HAND);
        }
        if MotionModule::is_end(boma) {
            // v2: the levitation Necro Blast ends the levitation
            start(fighter, "lv_exit", false);
        }
        return 0.into();
    }
    if ATTACKS.iter().any(|a| hash40(a) == m) && MotionModule::is_end(boma) {
        MODE[e] = Mode::Off;
        fighter.change_status(FIGHTER_STATUS_KIND_WAIT.into(), false.into());
        return 1.into();
    }
    0.into()
}

// ---------------------------------------------------------------- air flight
/// flight: gravity and stick control off, the STOP energy carries the flight speed (x and y, world). Once per
/// status: STOP reset to the FREE type with no stable speed / limit / brake (HDR's directional air dodge does the
/// same) - an air status leaves it in a type that ignores y (v1: only the first flight could go up / down)
unsafe fn fly_energy(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let e = entry(boma);
    let st = StatusModule::status_kind(boma);
    KineticModule::unable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY);
    KineticModule::unable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_CONTROL);
    if FLY_ST[e] != st {
        FLY_ST[e] = st;
        let (vx, vy) = VEL[e];
        sv_kinetic_energy!(reset_energy, fighter, FIGHTER_KINETIC_ENERGY_ID_STOP, ENERGY_STOP_RESET_TYPE_FREE, vx, vy,
                           0.0, 0.0, 0.0);
        sv_kinetic_energy!(set_stable_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.0, 0.0);
        sv_kinetic_energy!(set_limit_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_STOP, -1.0, -1.0);
        sv_kinetic_energy!(set_brake, fighter, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.0, 0.0);
    }
    KineticModule::enable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_STOP);
}

/// back to normal falling (the flight ran out during an aerial)
unsafe fn unfly_energy(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let vy = VEL[entry(boma)].1;
    sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.0, 0.0);
    KineticModule::unable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_STOP);
    KineticModule::enable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY);
    KineticModule::enable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_CONTROL);
    sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, vy.min(0.0));
}

unsafe fn steer(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let e = entry(boma);
    let (sx, sy) = stick(boma);
    let (vx, vy) = VEL[e];
    let v = (vx + (sx * FLY_X - vx) * FLY_EASE, vy + (sy * FLY_Y - vy) * FLY_EASE);
    VEL[e] = v;
    fly_energy(fighter);
    sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_STOP, v.0, v.1);
}

unsafe extern "C" fn fly_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let e = entry(boma);
    if StatusModule::situation_kind(boma) == *SITUATION_KIND_GROUND {
        MODE[e] = Mode::Off;
        fighter.change_status(FIGHTER_STATUS_KIND_LANDING.into(), false.into());
        return 1.into();
    }
    if fighter.sub_transition_group_check_air_cliff().get_bool() {
        MODE[e] = Mode::Off;
        return 1.into();
    }
    if TIME[e] <= 0 {
        MODE[e] = Mode::Off;
        fighter.change_status(FIGHTER_STATUS_KIND_FALL_SPECIAL.into(), false.into());
        return 1.into();
    }
    if fighter.sub_transition_group_check_air_attack().get_bool() {
        return 1.into();
    }
    // air dodge cancels the flight, freefall after it (lv_frame, DODGED). The flight's STOP
    // energy is cleared and gravity / control are back first, so ESCAPE_AIR starts from normal falling energies.
    if ControlModule::get_command_flag_cat(boma, 0) & *FIGHTER_PAD_CMD_CAT1_FLAG_AIR_ESCAPE != 0
        && !WorkModule::is_flag(boma, *FIGHTER_INSTANCE_WORK_ID_FLAG_DISABLE_ESCAPE_AIR)
    {
        MODE[e] = Mode::Off;
        FLY_ST[e] = -1;
        unfly_energy(fighter);
        DODGED[e] = true;
        fighter.change_status(FIGHTER_STATUS_KIND_ESCAPE_AIR.into(), true.into());
        return 1.into();
    }
    // v2: he keeps facing the way he faced (v1 turned to the stick)
    0.into()
}

// ---------------------------------------------------------------- every frame
unsafe extern "C" fn lv_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let e = entry(boma);
    let st = StatusModule::status_kind(boma);
    aura(boma, active_fx(boma));
    match MODE[e] {
        Mode::Fly => {
            let falling = st == *FIGHTER_STATUS_KIND_FALL || st == *FIGHTER_STATUS_KIND_FALL_AERIAL;
            let ours = st == *FIGHTER_STATUS_KIND_SPECIAL_HI || st == *FIGHTER_STATUS_KIND_ATTACK_AIR || falling;
            if !ours || StatusModule::situation_kind(boma) == *SITUATION_KIND_GROUND {
                MODE[e] = Mode::Off;
                FLY_ST[e] = -1;
                return;
            }
            TIME[e] -= 1;
            // an aerial during the flight leaves straight back into the flight at its cancel frame (otherwise the
            // aerial's own ending eased into the fall pose, then snapped to the levitation pose):
            // lv_fly's motion_list blend then eases from the aerial's pose
            if st == *FIGHTER_STATUS_KIND_ATTACK_AIR && TIME[e] > 0 && !StopModule::is_stop(boma) {
                let mk = MotionModule::motion_kind(boma);
                let cancel = FighterMotionModuleImpl::get_cancel_frame(boma, Hash40::new_raw(mk), true);
                if cancel > 0.0 && MotionModule::frame(boma) >= cancel {
                    fighter.change_status(FIGHTER_STATUS_KIND_SPECIAL_HI.into(), false.into());
                    return;
                }
            }
            if falling {
                // an aerial ended: back into the flight, or freefall once the time is up
                if TIME[e] > 0 {
                    fighter.change_status(FIGHTER_STATUS_KIND_SPECIAL_HI.into(), false.into());
                } else {
                    MODE[e] = Mode::Off;
                    fighter.change_status(FIGHTER_STATUS_KIND_FALL_SPECIAL.into(), false.into());
                }
                return;
            }
            if TIME[e] > 0 {
                steer(fighter);
            } else if TIME[e] == 0 && st == *FIGHTER_STATUS_KIND_ATTACK_AIR {
                unfly_energy(fighter);
            }
        }
        Mode::Ground => {
            if st != *FIGHTER_STATUS_KIND_SPECIAL_HI {
                MODE[e] = Mode::Off;
            }
        }
        Mode::Off if DODGED[e] => {
            // the air dodge that cancelled the flight ended in the air -> freefall; anything else clears it
            if st == *FIGHTER_STATUS_KIND_ESCAPE_AIR && StatusModule::situation_kind(boma) == *SITUATION_KIND_AIR {
                return;
            }
            DODGED[e] = false;
            if (st == *FIGHTER_STATUS_KIND_FALL || st == *FIGHTER_STATUS_KIND_FALL_AERIAL)
                && StatusModule::situation_kind(boma) == *SITUATION_KIND_AIR
            {
                fighter.change_status(FIGHTER_STATUS_KIND_FALL_SPECIAL.into(), false.into());
            }
        }
        Mode::Off => {
            // unique mechanic: a smash attack that hit -> hold jump -> grounded levitation (after the hitlag)
            let smash = st == *FIGHTER_STATUS_KIND_ATTACK_S4 || st == *FIGHTER_STATUS_KIND_ATTACK_HI4
                || st == *FIGHTER_STATUS_KIND_ATTACK_LW4;
            if smash && StatusModule::situation_kind(boma) == *SITUATION_KIND_GROUND
                && AttackModule::is_infliction_status(boma, *COLLISION_KIND_MASK_HIT)
                && !StopModule::is_stop(boma)
                && ControlModule::check_button_on(boma, *CONTROL_PAD_BUTTON_JUMP)
            {
                fighter.change_status(FIGHTER_STATUS_KIND_SPECIAL_HI.into(), false.into());
            }
        }
    }
}

// ---------------------------------------------------------------- scripts (hit_probe.py on lv/final)
// v3: LIFT 0.8 and the drops from the float slowed to ~SC2's own frame counts (lv_build.py) -> later windows
/// Heaven and Hell (LV A): the axe sweeps round the front at y ~17 (f15-17)
unsafe extern "C" fn game_lvattackn(agent: &mut L2CAgentBase) {
    at(agent, 15.0);
    if macros::is_excute(agent) {
        let h = axe_h(13.0, 40, 90, 0, 45, 1.2, *ATTACK_SOUND_LEVEL_L);
        axe(agent, 0, h, 5.5);
        line(agent, 2, h, 4.0, 17.0, 3.0, 17.0, 13.0);
    }
    at(agent, 18.0);
    clear(agent);
}
// sounds: a grunt on each + impacts on the floor
unsafe extern "C" fn sound_lvattackn(agent: &mut L2CAgentBase) {
    se(agent, 13.0, "vc_ganon_attack06");
    se(agent, 14.0, "se_ganon_swing_l");
}

/// Sigil of Hellspawn (LV B): overhead chop down to the floor in front (y 24 z 10 -> y 2 z 13, f14-16)
unsafe extern "C" fn game_lvattacks(agent: &mut L2CAgentBase) {
    at(agent, 14.0);
    if macros::is_excute(agent) {
        let h = axe_h(14.0, 50, 85, 0, 50, 1.3, *ATTACK_SOUND_LEVEL_L);
        axe(agent, 0, h, 5.5);
        line(agent, 2, h, 4.0, 12.0, 8.0, 2.0, 15.0);
    }
    at(agent, 17.0);
    clear(agent);
}
unsafe extern "C" fn sound_lvattacks(agent: &mut L2CAgentBase) {
    se(agent, 12.0, "vc_ganon_attack07");
    se(agent, 13.0, "se_ganon_swing_l");
    se(agent, 16.0, "se_ganon_smash_l02");      // the chop hits the floor
}

/// Demonic Realm (LV B+K): the axe swings up from the floor in front (y 0 z 4 -> y 27 z 8, f20-22)
unsafe extern "C" fn game_lvattackhi(agent: &mut L2CAgentBase) {
    at(agent, 20.0);
    if macros::is_excute(agent) {
        let h = axe_h(12.0, 85, 85, 0, 60, 1.1, *ATTACK_SOUND_LEVEL_M);
        axe(agent, 0, h, 5.5);
        line(agent, 2, h, 4.0, 3.0, 8.0, 25.0, 9.0);
    }
    at(agent, 23.0);
    clear(agent);
}
unsafe extern "C" fn sound_lvattackhi(agent: &mut L2CAgentBase) {
    se(agent, 18.0, "vc_ganon_attack06");
    se(agent, 19.0, "se_ganon_swing_ll");
}

/// Shadow Stalker Dive (LV 2A): low axe sweep along the floor in front (y 4-12, z 8-14, f18-20)
unsafe extern "C" fn game_lvattacklw(agent: &mut L2CAgentBase) {
    at(agent, 18.0);
    if macros::is_excute(agent) {
        let h = axe_h(11.0, 30, 85, 0, 50, 1.0, *ATTACK_SOUND_LEVEL_M);
        axe(agent, 0, h, 5.0);
        line(agent, 2, h, 4.0, 3.0, 4.0, 4.0, 14.0);
    }
    at(agent, 21.0);
    clear(agent);
}
unsafe extern "C" fn sound_lvattacklw(agent: &mut L2CAgentBase) {
    se(agent, 16.0, "vc_ganon_attack05");
    se(agent, 17.0, "se_ganon_swing_m");
    se(agent, 18.0, "se_ganon_smash_s01");      // the sweep scrapes the floor
}

/// Retribution Overdrive (LV K): diving kick, both feet forward and down (feet y 22 -> 1 at z 10-13, f11-19)
unsafe extern "C" fn game_lvspeciallw(agent: &mut L2CAgentBase) {
    at(agent, 11.0);
    if macros::is_excute(agent) {
        let h = kick_h(12.0, 45, 80, 0, 50, 1.1, *ATTACK_SOUND_LEVEL_M);
        leg(agent, 0, "l", h, 4.5);
        leg(agent, 2, "r", h, 4.5);
    }
    at(agent, 20.0);
    clear(agent);
}
unsafe extern "C" fn sound_lvspeciallw(agent: &mut L2CAgentBase) {
    se(agent, 9.0, "vc_ganon_attack08");
    se(agent, 10.0, "se_ganon_swing_l");
    se(agent, 19.0, "se_ganon_smash_l01");      // both feet slam into the floor
}

unsafe extern "C" fn no_script(_agent: &mut L2CAgentBase) {}

pub fn install(agent: &mut Agent) {
    agent
        .status(Pre, *FIGHTER_STATUS_KIND_SPECIAL_HI, special_hi_pre)
        .status(Main, *FIGHTER_STATUS_KIND_SPECIAL_HI, special_hi_main)
        .status(Exec, *FIGHTER_STATUS_KIND_SPECIAL_HI, special_hi_exec)
        .status(End, *FIGHTER_STATUS_KIND_SPECIAL_HI, special_hi_end)
        .on_line(Main, lv_frame)
        .acmd("game_lvattackn", game_lvattackn, Low)
        .acmd("sound_lvattackn", sound_lvattackn, Low)
        .acmd("effect_lvattackn", crate::fx::lvattackn, Low)
        .acmd("game_lvattacks", game_lvattacks, Low)
        .acmd("sound_lvattacks", sound_lvattacks, Low)
        .acmd("effect_lvattacks", crate::fx::lvattacks, Low)
        .acmd("game_lvattackhi", game_lvattackhi, Low)
        .acmd("sound_lvattackhi", sound_lvattackhi, Low)
        .acmd("effect_lvattackhi", crate::fx::lvattackhi, Low)
        .acmd("game_lvattacklw", game_lvattacklw, Low)
        .acmd("sound_lvattacklw", sound_lvattacklw, Low)
        .acmd("effect_lvattacklw", crate::fx::lvattacklw, Low)
        .acmd("game_lvspeciallw", game_lvspeciallw, Low)
        .acmd("sound_lvspeciallw", sound_lvspeciallw, Low)
        .acmd("effect_lvspeciallw", crate::fx::lvspeciallw, Low);
    // empty scripts only where nobody else registers one (these placeholders used to shadow fx2's
    // effect / sound scripts of lvstart / lvexit / lvspecialn - Levitate's Necro Blast was silent - and fx.rs's
    // trails of lvattackn / hi / speciallw)
    for s in ["lvstart", "lvfloat", "lvexit", "lvfly", "lvspecialn"] {
        for k in ["game_", "expression_"] {
            agent.acmd(&format!("{k}{s}"), no_script, Low);
        }
    }
    for s in ["lvfloat", "lvfly"] {
        for k in ["effect_", "sound_"] {
            agent.acmd(&format!("{k}{s}"), no_script, Low);
        }
    }
    for s in ["lvattackn", "lvattacks", "lvattackhi", "lvattacklw", "lvspeciallw"] {
        agent.acmd(&format!("expression_{s}"), no_script, Low);
    }
}
