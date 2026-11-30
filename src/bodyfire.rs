//! Green necroplasm fire all over Spawn's body, like an aura, for side-B's wind-up and Levitate, plus his hands
//! while Necro Blast gathers.
//! History (ef_common.eff emitter lists = the strings after each P_Cmn* set name):
//!   v2 sys_flame (P_CmnFlame) = a fire EXPLOSION: flareBase, smokeBomb, fireImpact, impactflash1 + EASL (a light),
//!      impactring, debris -> green fire but it lit his body ORANGE (set_rgb doesn't touch lights);
//!   v4/v5 sys_final_aura (P_CmnFinalAura: flare1 / fire1 / fire1_alpha / particle1, each with EAC0 / EAC1 colour
//!      animation) -> turned BLUE (its own colour animation wins) and only sparse wisps, didn't cover him.
//!   v6 (now) sys_damage_fire (P_CmnDamageFire = the fire on a burning fighter: smoke1, flare1_add, fire1, flare2_add,
//!      fire2, spark1, spark2 - NO light tag, NO colour animation), recoloured with AURA_RGB (set_rgb MULTIPLIES:
//!      orange * (0.05, 1.8, 0.25) = bright green), on 7 body parts; re-lit on a staggered cycle without killing
//!      (one-shot bursts overlap into a steady burn; is_exist_effect is unreliable for these), all killed with
//!      kill_kind when it stops (a real burn from an enemy fire attack ending at the same moment is harmless).
//!   body: while levitate::active_fx, and in side-B's wind-up (special_s_start f2-30, before the snap);
//!   hands: Necro Blast's gather (special_n f3-15, special_air_n f2-12, lv_special_n f4-16).
use smash::{app::{lua_bind::*, *}, hash40, lib::lua_const::*, lua2cpp::*, phx::*};
use smashline::*;

/// colour multiplier on the orange fire (drops red, boosts green)
pub const AURA_RGB: (f32, f32, f32) = (0.05, 1.8, 0.25);
const EFF: &str = "sys_damage_fire";
/// a new burst on each part every RELIGHT frames, parts staggered by STAGGER
const RELIGHT: i32 = 12;
const STAGGER: i32 = 2;
/// side-B wind-up: fire from SIDEB_FROM until the snap (the lunge's travel starts at f31)
const SIDEB_FROM: f32 = 2.0;
const SIDEB_TO: f32 = 31.0;
/// Necro Blast gather windows (motion, from, shot)
const NECRO: [(&str, f32, f32); 3] = [("special_n", 3.0, 15.0), ("special_air_n", 2.0, 12.0), ("lv_special_n", 4.0, 16.0)];
const BODY: [(&str, f32); 7] = [("hip", 0.8), ("bust", 0.8), ("head", 0.6), ("arml", 0.6), ("armr", 0.6),
                                ("kneel", 0.6), ("kneer", 0.6)];
const HANDS: [(&str, f32); 2] = [("handl", 0.4), ("handr", 0.4)];

static mut ON: [bool; 8] = [false; 8];
static mut T: [i32; 8] = [0; 8];

unsafe fn entry(boma: *mut BattleObjectModuleAccessor) -> usize {
    WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize % 8
}

unsafe fn burst(boma: *mut BattleObjectModuleAccessor, bone: &str, size: f32) {
    let zero = Vector3f { x: 0.0, y: 0.0, z: 0.0 };
    let h = EffectModule::req_follow(boma, Hash40::new(EFF), Hash40::new(bone), &zero, &zero, size, true, 0, 0, 0, 0,
                                     0, false, false) as u32;
    EffectModule::set_rgb(boma, h, AURA_RGB.0, AURA_RGB.1, AURA_RGB.2);
}

unsafe extern "C" fn fire_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let e = entry(boma);
    let m = MotionModule::motion_kind(boma);
    let f = MotionModule::frame(boma);
    let sideb = m == hash40("special_s_start") && f >= SIDEB_FROM && f < SIDEB_TO;
    let body = sideb || crate::levitate::active_fx(boma);
    let hands = NECRO.iter().any(|&(name, a, b)| m == hash40(name) && f >= a && f < b);
    if !body && !hands {
        if ON[e] {
            EffectModule::kill_kind(boma, Hash40::new(EFF), false, true);
            ON[e] = false;
        }
        return;
    }
    if !ON[e] {
        ON[e] = true;
        T[e] = 0;
    }
    let t = T[e];
    let parts: &[(&str, f32)] = if body { &BODY } else { &HANDS };
    for (k, &(bone, size)) in parts.iter().enumerate() {
        if t == 0 || (t + k as i32 * STAGGER) % RELIGHT == 0 {
            burst(boma, bone, size);
        }
    }
    T[e] += 1;
}

pub fn install(agent: &mut Agent) {
    agent.on_line(Main, fire_frame);
}
