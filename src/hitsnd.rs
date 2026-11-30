//! Axe hit sounds: the SC2 slash sounds play only when an axe hitbox actually hits.
//! Spawn's SC2 weapon sounds are HIT sounds (slashes), not swing whooshes, so they play only when an axe hitbox
//! actually hits someone; swings keep Ganon's whooshes (se_ganon_swing_*).
//!   - every axe hitbox (sound kind CUTUP, built by normals::atk / line) gets the hit sound NONE instead, so the
//!     game's own slash hit sound doesn't double the SC2 one, and `note` remembers the strongest axe hitbox's sound
//!     level for the current motion;
//!   - on the frame Spawn inflicts a hit (AttackModule::is_infliction, hits only - not shields) during that motion,
//!     the SC2 slash for that level plays: S light, M medium, L heavy, smash attacks the big slash.
//! When an axe hitbox hits a SHIELD instead, an SC2 metal clang plays (appeal_l01 light / medium, appeal_l02 heavy /
//! smash attacks; Ganon's down-taunt SE tracks).
//! The slashes live in Spawn's se_ganon_c96 bank in Ganon's taunt SE tracks (unused: Spawn's taunts have no
//! motion), built by tools/smash/sound_build.py.
use smash::{app::{lua_bind::*, *}, lib::lua_const::*, lua2cpp::*, phx::Hash40};
use smashline::*;

/// strongest axe hitbox sound level set in AXE_MOTION (-1 = no axe hitbox in this motion)
static mut AXE_LVL: [i32; 8] = [-1; 8];
static mut AXE_MOTION: [u64; 8] = [0; 8];

/// Called for every hitbox Spawn's scripts make: returns the hit-sound kind to use.
pub unsafe fn note(agent: &mut L2CAgentBase, lvl: i32, snd: i32) -> i32 {
    if snd != *COLLISION_SOUND_ATTR_CUTUP {
        return snd;
    }
    let boma = agent.module_accessor;
    let e = WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize;
    if e < 8 {
        let m = MotionModule::motion_kind(boma);
        if AXE_MOTION[e] != m {
            AXE_MOTION[e] = m;
            AXE_LVL[e] = -1;
        }
        AXE_LVL[e] = AXE_LVL[e].max(lvl);
    }
    *COLLISION_SOUND_ATTR_NONE
}

unsafe extern "C" fn hit_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    // the whip (air side-B): its hitboxes have no hit sound; Simon's whip hit plays when it connects
    if crate::whip::is_whip_motion(MotionModule::motion_kind(boma))
        && AttackModule::is_infliction(boma, *COLLISION_KIND_MASK_HIT)
    {
        SoundModule::play_se(boma, Hash40::new("se_ganon_special_h04"), true, false, false, false, enSEType(0));
        return;
    }
    let e = WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize;
    if e >= 8 || AXE_LVL[e] < 0 {
        return;
    }
    if MotionModule::motion_kind(boma) != AXE_MOTION[e] {
        AXE_LVL[e] = -1;
        return;
    }
    let s = StatusModule::status_kind(boma);
    let smash = s == *FIGHTER_STATUS_KIND_ATTACK_S4 || s == *FIGHTER_STATUS_KIND_ATTACK_HI4
        || s == *FIGHTER_STATUS_KIND_ATTACK_LW4;
    let lvl = AXE_LVL[e];
    if !AttackModule::is_infliction(boma, *COLLISION_KIND_MASK_HIT) {
        // the axe hit a SHIELD: SC2 metal clang, over the game's own shield-hit sound
        if AttackModule::is_infliction(boma, *COLLISION_KIND_MASK_SHIELD) {
            let name = if smash || lvl >= *ATTACK_SOUND_LEVEL_L { "se_ganon_appeal_l02" } else { "se_ganon_appeal_l01" };
            SoundModule::play_se(boma, Hash40::new(name), true, false, false, false, enSEType(0));
        }
        return;
    }
    let name = if smash {
        "se_ganon_appeal_h02"           // big slash
    } else if lvl >= *ATTACK_SOUND_LEVEL_L {
        "se_ganon_appeal_h01"           // heavy slash
    } else if lvl >= *ATTACK_SOUND_LEVEL_M {
        "se_ganon_appeal_s02"           // medium slash
    } else {
        "se_ganon_appeal_s01"           // light slash
    };
    SoundModule::play_se(boma, Hash40::new(name), true, false, false, false, enSEType(0));
}

pub fn install(agent: &mut Agent) {
    agent.on_line(Main, hit_frame);
}
