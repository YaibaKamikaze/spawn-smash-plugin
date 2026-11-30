//! AIR side-B: the whip. Simon's forward air as the base, Corrin's side-B air feel:
//!   - Spawn stalls when it starts and falls slowly; at frame 10 the stick picks the lash: up / forward / down =
//!     Simon's fair-hi / fair / fair-lo (like Simon's own fair).
//!   - CHARGE like a smash attack: a tap lashes normally; holding special slows the wind-up
//!     (1/6 speed from f3, up to 60 game frames = smash attack max hold) instead of freezing it, with Smash's charge
//!     sparkle / start sound / hold rumble and a tremble; damage and base knockback up to 1.4x like smash attacks.
//!   - The whip: Simon's whip lives in Spawn's axe article (tools/smash/whip_into_sword.py); the article plays
//!     whip_f / whip_hi / whip_lw (axe scaled away, whip shown) and otherwise whip_idle (whip hidden).
//!   - Hitboxes from tools/smash/whip_probe.py: fully out on f15, retracting f16-17. Sweet spot on the tip.
//!   - Once per airtime (reset on landing, ledge grab, getting hit). Normal fall afterwards.
//! Ground side-B stays Unholy Veil (specials.rs): the status is shared, so the original runs on the ground.
use smash::{app::{lua_bind::*, sv_animcmd::*, *}, hash40, lib::{lua_const::*, L2CValue}, lua2cpp::*, phx::*};
use smash_script::*;
use smashline::{Priority::*, *};
use crate::normals::{atk, line, H};

const LASH_FRAME: f32 = 10.0;
const FALL_START: f32 = 0.45;
const FALL_CHARGE: f32 = 0.25;
const FALL_LASH: f32 = 1.0;
const HOLD_FROM: f32 = 3.0; // a tap shorter than this lashes normally
const HOLD_TO: f32 = 13.0; // the lash (hitboxes f15) always runs at full speed
const HOLD_RATE: f32 = 1.0 / 6.0;
const CHARGE_MAX: i32 = 60;
const TREMBLE: f32 = 0.3;

static mut CHARGE: [i32; 8] = [0; 8];
static mut CHARGING: [bool; 8] = [false; 8];
static mut CHARGE_DONE: [bool; 8] = [false; 8];
static mut JITTER: [f32; 8] = [0.0; 8];

/// Damage / base knockback multiplier from the charge: 1.0 .. 1.4 (smash attacks)
unsafe fn charge_mul(boma: *mut BattleObjectModuleAccessor) -> f32 {
    1.0 + 0.4 * CHARGE[entry(boma)] as f32 / CHARGE_MAX as f32
}

unsafe fn set_rates(boma: *mut BattleObjectModuleAccessor, rate: f32) {
    MotionModule::set_rate(boma, rate);
    ArticleModule::set_rate(boma, *FIGHTER_GANON_GENERATE_ARTICLE_SWORD, rate);
}

/// visual tremble: shift sideways by +-TREMBLE, alternating each frame (net zero)
unsafe fn tremble(boma: *mut BattleObjectModuleAccessor, on: bool) {
    let e = entry(boma);
    let want = if on { if CHARGE[e] % 2 == 0 { TREMBLE } else { -TREMBLE } } else { 0.0 };
    let d = want - JITTER[e];
    if d != 0.0 {
        let p = *PostureModule::pos(boma);
        PostureModule::set_pos(boma, &Vector3f { x: p.x + d, y: p.y, z: p.z });
        JITTER[e] = want;
    }
}

/// Smash's charge sparkle (as in Ganon's effect_attacks4charge: sys_smash_flash_s every 5 f, random spread 4)
unsafe fn sparkle(boma: *mut BattleObjectModuleAccessor, k: i32) {
    let r = |i: i32| (((k * 37 + i * 101) % 17) as f32 / 8.0 - 1.0) * 4.0;
    let pos = Vector3f { x: r(1), y: 4.0 + r(2), z: r(3) };
    let rot = Vector3f { x: 0.0, y: 0.0, z: 0.0 };
    EffectModule::req_follow(boma, Hash40::new("sys_smash_flash_s"), Hash40::new("haver"), &pos, &rot, 1.0, true, 0,
                             0, 0, 0, 0, false, false);
}

unsafe fn end_charge(boma: *mut BattleObjectModuleAccessor) {
    let e = entry(boma);
    if CHARGING[e] {
        CHARGING[e] = false;
        tremble(boma, false);
        ControlModule::stop_rumble(boma, true);
    }
}

static mut USED_AIR: [bool; 8] = [false; 8];
static mut LASHING: [bool; 8] = [false; 8];

unsafe fn entry(boma: *mut BattleObjectModuleAccessor) -> usize {
    WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize % 8
}

pub fn is_whip_motion(mot: u64) -> bool {
    mot == hash40("special_air_s_f") || mot == hash40("special_air_s_hi") || mot == hash40("special_air_s_lw")
}

unsafe fn article_motion(boma: *mut BattleObjectModuleAccessor, name: &str, frame: f32) {
    let sword = *FIGHTER_GANON_GENERATE_ARTICLE_SWORD;
    if !ArticleModule::is_exist(boma, sword) {
        ArticleModule::generate_article(boma, sword, false, -1);
    }
    ArticleModule::change_motion(boma, sword, Hash40::new(name), false, frame);
}

// ---------------------------------------------------------------- once per airtime
/// The real block is check_special_s (vanilla's per-fighter "can side-B start" callback, global_table[0x39] =
/// CHECK_SPECIAL_S_UNIQ, next to HDR's 0x3A up-B / 0x3B down-B). It refuses side-B before any status change.
/// (Redirecting a started side-B to FALL in the same frame crashed: FALL re-read the same press -> side-B ->
/// FALL ... until the stack overflowed.)
const CHECK_SPECIAL_S_UNIQ: i32 = 0x39;
static mut ORIG_CHECK_S: usize = 0;

unsafe extern "C" fn check_special_s(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    if StatusModule::situation_kind(boma) == *SITUATION_KIND_AIR && USED_AIR[entry(boma)] {
        return false.into();
    }
    if ORIG_CHECK_S != 0 {
        let orig: extern "C" fn(&mut L2CFighterCommon) -> L2CValue = std::mem::transmute(ORIG_CHECK_S);
        return orig(fighter);
    }
    true.into()
}

unsafe fn install_check(fighter: &mut L2CFighterCommon) {
    let ours = check_special_s as *const () as usize;
    let cur = if fighter.global_table[CHECK_SPECIAL_S_UNIQ].get_bool() {
        fighter.global_table[CHECK_SPECIAL_S_UNIQ].get_ptr() as usize
    } else {
        0
    };
    if cur != ours {
        if cur != 0 {
            ORIG_CHECK_S = cur; // keep whatever vanilla had and chain to it
        }
        fighter.global_table[CHECK_SPECIAL_S_UNIQ].assign(&L2CValue::Ptr(ours as _));
    }
}

/// Should never run (check_special_s refuses the start); if it does, leave on the NEXT frame, never in the same one.
unsafe extern "C" fn used_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let st = if StatusModule::situation_kind(fighter.module_accessor) == *SITUATION_KIND_GROUND {
        FIGHTER_STATUS_KIND_LANDING
    } else {
        FIGHTER_STATUS_KIND_FALL
    };
    fighter.change_status(st.into(), false.into());
    1.into()
}

// ---------------------------------------------------------------- status (shared with the ground Unholy Veil)
unsafe extern "C" fn special_s_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    if StatusModule::situation_kind(boma) != *SITUATION_KIND_AIR {
        return original_status(Main, fighter, *FIGHTER_STATUS_KIND_SPECIAL_S)(fighter);
    }
    let e = entry(boma);
    if USED_AIR[e] {
        return fighter.sub_shift_status_main(L2CValue::Ptr(used_loop as *const () as _));
    }
    USED_AIR[e] = true;
    LASHING[e] = false;
    CHARGE[e] = 0;
    CHARGING[e] = false;
    CHARGE_DONE[e] = false;
    JITTER[e] = 0.0;
    // Corrin-like stall: momentum cut, then a slow fall
    let vx = KineticModule::get_sum_speed_x(boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_FALL);
    sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, 0.0);
    sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_CONTROL, vx * 0.4, 0.0);
    sv_kinetic_energy!(set_limit_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, FALL_START);
    MotionModule::change_motion(boma, Hash40::new("special_air_s_f"), 0.0, 1.0, false, 0.0, false, false);
    article_motion(boma, "whip_f", 0.0);
    fighter.sub_shift_status_main(L2CValue::Ptr(whip_loop as *const () as _))
}

unsafe extern "C" fn whip_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let e = entry(boma);
    if fighter.sub_transition_group_check_air_cliff().get_bool() {
        return 1.into();
    }
    if StatusModule::situation_kind(boma) == *SITUATION_KIND_GROUND {
        end_charge(boma);
        fighter.change_status(FIGHTER_STATUS_KIND_LANDING.into(), false.into());
        return 1.into();
    }
    let f = MotionModule::frame(boma);
    // charge: hold special through the wind-up = slow motion, like a smash attack hold
    if !CHARGE_DONE[e] && f >= HOLD_FROM {
        let held = ControlModule::check_button_on(boma, *CONTROL_PAD_BUTTON_SPECIAL);
        if held && f < HOLD_TO && CHARGE[e] < CHARGE_MAX {
            if !CHARGING[e] {
                CHARGING[e] = true;
                set_rates(boma, HOLD_RATE);
                sv_kinetic_energy!(set_limit_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, FALL_CHARGE);
                SoundModule::play_se(boma, Hash40::new("se_common_smash_start"), true, false, false, false,
                                     enSEType(0));
                ControlModule::set_rumble(boma, Hash40::new("rbkind_smashhold1"), 0, true, 0x50000000);
            }
            if CHARGE[e] % 5 == 0 {
                sparkle(boma, CHARGE[e]);
            }
            CHARGE[e] += 1;
            tremble(boma, true);
            if CHARGE[e] == CHARGE_MAX {
                ControlModule::set_rumble(boma, Hash40::new("rbkind_smashhold2"), 0, true, 0x50000000);
            }
        } else {
            CHARGE_DONE[e] = true;
            if CHARGING[e] {
                end_charge(boma);
                set_rates(boma, 1.0);
            }
        }
    }
    if !LASHING[e] && f >= LASH_FRAME {
        // the stick picks the angle (like Simon's fair)
        LASHING[e] = true;
        let sy = ControlModule::get_stick_y(boma);
        let (body, whip) = if sy > 0.5 {
            ("special_air_s_hi", "whip_hi")
        } else if sy < -0.5 {
            ("special_air_s_lw", "whip_lw")
        } else {
            ("special_air_s_f", "whip_f")
        };
        let rate = if CHARGING[e] { HOLD_RATE } else { 1.0 };
        if body != "special_air_s_f" {
            MotionModule::change_motion(boma, Hash40::new(body), f, rate, false, 0.0, false, false);
            article_motion(boma, whip, f);
            ArticleModule::set_rate(boma, *FIGHTER_GANON_GENERATE_ARTICLE_SWORD, rate);
        }
        if !CHARGING[e] {
            sv_kinetic_energy!(set_limit_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, FALL_LASH);
        }
    }
    if CHARGE_DONE[e] && LASHING[e] && f >= HOLD_TO {
        sv_kinetic_energy!(set_limit_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, FALL_LASH);
    }
    if MotionModule::is_end(boma) {
        fighter.change_status(FIGHTER_STATUS_KIND_FALL.into(), false.into());
        return 1.into();
    }
    0.into()
}

unsafe extern "C" fn special_s_exec(fighter: &mut L2CFighterCommon) -> L2CValue {
    if StatusModule::situation_kind(fighter.module_accessor) != *SITUATION_KIND_AIR
        && !is_whip_motion(MotionModule::motion_kind(fighter.module_accessor))
    {
        return original_status(Exec, fighter, *FIGHTER_STATUS_KIND_SPECIAL_S)(fighter);
    }
    0.into()
}

/// Once per airtime: back on landing, ledge grab, or getting hit.
unsafe extern "C" fn reset_frame(fighter: &mut L2CFighterCommon) {
    install_check(fighter);
    let boma = fighter.module_accessor;
    let e = entry(boma);
    let st = StatusModule::status_kind(boma);
    if st != *FIGHTER_STATUS_KIND_SPECIAL_S {
        if CHARGING[e] {
            // left the move mid-charge (hit, ledge grab, ...): rumble off, tremble offset dropped
            CHARGING[e] = false;
            JITTER[e] = 0.0;
            ControlModule::stop_rumble(boma, true);
        }
    }
    if !USED_AIR[e] {
        return;
    }
    let st = StatusModule::status_kind(boma);
    if StatusModule::situation_kind(boma) == *SITUATION_KIND_GROUND
        || [*FIGHTER_STATUS_KIND_CLIFF_CATCH, *FIGHTER_STATUS_KIND_CLIFF_WAIT, *FIGHTER_STATUS_KIND_DAMAGE,
            *FIGHTER_STATUS_KIND_DAMAGE_AIR, *FIGHTER_STATUS_KIND_DAMAGE_FLY, *FIGHTER_STATUS_KIND_DAMAGE_FLY_ROLL,
            *FIGHTER_STATUS_KIND_DAMAGE_FLY_METEOR, *FIGHTER_STATUS_KIND_DEAD, *FIGHTER_STATUS_KIND_REBIRTH]
            .contains(&st)
    {
        USED_AIR[e] = false;
    }
}

// ---------------------------------------------------------------- hitboxes (whip_probe.py)
/// (y, z) of the whip handle and tip on frames 15 / 16 / 17
struct Path3 {
    handle: [(f32, f32); 3],
    tip: [(f32, f32); 3],
    ang: u64,
}

unsafe fn lash(agent: &mut L2CAgentBase, p: &Path3) {
    for (k, fr) in [15.0, 16.0, 17.0].iter().enumerate() {
        frame(agent.lua_state_agent, *fr);
        if macros::is_excute(agent) {
            let m = charge_mul(agent.module_accessor);
            AttackModule::clear_all(agent.module_accessor);
            let (hy, hz) = p.handle[k];
            let (ty, tz) = p.tip[k];
            // the tip: sweet spot
            let sweet = H { dmg: 11.0 * m, ang: p.ang, kbg: 95, fkb: 0, bkb: (40.0 * m) as i32, lag: 1.3,
                            attr: "collision_attr_normal", lvl: *ATTACK_SOUND_LEVEL_L,
                            snd: *COLLISION_SOUND_ATTR_NONE, reg: *ATTACK_REGION_WHIP, lr: *ATTACK_LR_CHECK_F };
            atk(agent, 0, "top", sweet, 4.5, 0.0, ty, tz);
            // the rest of the whip: sourspot, handle to just short of the tip
            let sour = H { dmg: 6.0 * m, ang: 361, kbg: 60, fkb: 0, bkb: 25, lag: 1.0,
                           attr: "collision_attr_normal", lvl: *ATTACK_SOUND_LEVEL_M,
                           snd: *COLLISION_SOUND_ATTR_NONE, reg: *ATTACK_REGION_WHIP, lr: *ATTACK_LR_CHECK_F };
            let (my, mz) = (hy + (ty - hy) * 0.8, hz + (tz - hz) * 0.8);
            line(agent, 1, sour, 3.0, hy, hz, my, mz);
        }
    }
    frame(agent.lua_state_agent, 18.0);
    if macros::is_excute(agent) {
        AttackModule::clear_all(agent.module_accessor);
    }
}

unsafe extern "C" fn game_specialairsf(agent: &mut L2CAgentBase) {
    lash(agent, &Path3 { handle: [(11.0, 13.0), (10.6, 9.8), (11.0, 4.8)], tip: [(9.0, 42.0), (9.2, 34.4), (9.1, 24.9)], ang: 40 });
}

unsafe extern "C" fn game_specialairshi(agent: &mut L2CAgentBase) {
    lash(agent, &Path3 { handle: [(15.4, 13.0), (13.9, 10.2), (12.3, 5.3)], tip: [(24.8, 40.6), (21.4, 33.6), (17.6, 24.8)], ang: 70 });
}

unsafe extern "C" fn game_specialairslw(agent: &mut L2CAgentBase) {
    lash(agent, &Path3 { handle: [(6.0, 12.3), (7.0, 9.1), (9.4, 4.4)], tip: [(-6.3, 38.9), (-3.2, 31.6), (0.4, 22.5)], ang: 30 });
}

pub fn install(agent: &mut Agent) {
    agent
        .status(Main, *FIGHTER_STATUS_KIND_SPECIAL_S, special_s_main)
        .status(Exec, *FIGHTER_STATUS_KIND_SPECIAL_S, special_s_exec)
        .acmd("game_specialairsf", game_specialairsf, Low)
        .acmd("game_specialairshi", game_specialairshi, Low)
        .acmd("game_specialairslw", game_specialairslw, Low)
        .acmd("effect_specialairsf", crate::fx2::effect_whipf, Low)
        .acmd("effect_specialairshi", crate::fx2::effect_whiphi, Low)
        .acmd("effect_specialairslw", crate::fx2::effect_whiplw, Low)
        .acmd("sound_specialairsf", crate::fx2::sound_whip, Low)
        .acmd("sound_specialairshi", crate::fx2::sound_whip, Low)
        .acmd("sound_specialairslw", crate::fx2::sound_whip, Low)
        .on_line(Main, reset_frame);
}
