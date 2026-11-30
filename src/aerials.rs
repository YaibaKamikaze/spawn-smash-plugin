//! New aerials: nair (Necalli jumping MK), fair (Falke heavy kick), dair (Retribution Overdrive: spike, then drill).
//!
//! Strike frames (motion frames, hit_probe.py --no-trans):
//!   nair  right foot snaps out 3-5 (toe 13-14 forward), then stays out to ~18 (lingering sex-kick part)
//!   fair  left knee/foot thrust lands on 8 (Falke's 1-frame knee snap) and stays out to ~20
//!   dair  both feet drive down-forward 14-16 (toes y 11 -> 4, z 7 -> 12) = spike sweetspot; 17-30 the legs
//!         drill below him (toes y 1.5-5, z 4-12); 31+ he comes out of it into fall_aerial.
//! Landing lag outside the ENABLE_LANDING window auto-cancels; the lag itself is fighter_param's
//! landing_attack_air_frame_n/f/lw (10/13/16).
use smash::{app::{lua_bind::*, sv_animcmd::*}, lib::lua_const::*, lua2cpp::*};
use smash_script::*;
use smashline::{Priority::*, *};

use crate::normals::{at, atk, clear, expr, kick_h, leg, rate, se};

// ---------------------------------------------------------------- nair: hit on game frame 6, lingers to 18
unsafe extern "C" fn game_nair(agent: &mut L2CAgentBase) {
    macros::FT_MOTION_RATE_RANGE(agent, 0.0, 3.0, 5.0);
    frame(agent.lua_state_agent, 2.0);
    if macros::is_excute(agent) {
        WorkModule::on_flag(agent.module_accessor, *FIGHTER_STATUS_ATTACK_AIR_FLAG_ENABLE_LANDING);
    }
    at(agent, 3.0);
    macros::FT_MOTION_RATE(agent, 1.0);
    if macros::is_excute(agent) {
        let h = kick_h(11.0, 361, 95, 0, 30, 1.0, *ATTACK_SOUND_LEVEL_M);
        leg(agent, 0, "r", h, 4.5);
    }
    at(agent, 6.0);
    if macros::is_excute(agent) {
        let h = kick_h(7.0, 361, 80, 0, 20, 1.0, *ATTACK_SOUND_LEVEL_S);
        leg(agent, 0, "r", h, 3.8);
    }
    at(agent, 19.0);
    clear(agent);
    at(agent, 24.0);
    if macros::is_excute(agent) {
        WorkModule::off_flag(agent.module_accessor, *FIGHTER_STATUS_ATTACK_AIR_FLAG_ENABLE_LANDING);
    }
}
unsafe extern "C" fn sound_attackairn(agent: &mut L2CAgentBase) { se(agent, 2.0, "se_ganon_swing_m"); }
unsafe extern "C" fn expression_attackairn(agent: &mut L2CAgentBase) { expr(agent, 3.0, false); }

// ---------------------------------------------------------------- fair: hit on game frame 6, snappier overall
// (an earlier version felt too smooth and slow: the wind-up was slowed to 1.6x and the rest played at full length)
unsafe extern "C" fn game_fair(agent: &mut L2CAgentBase) {
    macros::FT_MOTION_RATE_RANGE(agent, 0.0, 8.0, 6.0);
    frame(agent.lua_state_agent, 3.0);
    if macros::is_excute(agent) {
        WorkModule::on_flag(agent.module_accessor, *FIGHTER_STATUS_ATTACK_AIR_FLAG_ENABLE_LANDING);
    }
    at(agent, 8.0);
    macros::FT_MOTION_RATE(agent, 1.0);
    if macros::is_excute(agent) {
        let h = kick_h(16.0, 361, 92, 0, 35, 1.2, *ATTACK_SOUND_LEVEL_L);
        leg(agent, 0, "l", h, 4.8);
    }
    at(agent, 11.0);
    if macros::is_excute(agent) {
        let h = kick_h(10.0, 361, 80, 0, 20, 1.0, *ATTACK_SOUND_LEVEL_M);
        leg(agent, 0, "l", h, 4.0);
    }
    at(agent, 19.0);
    clear(agent);
    macros::FT_MOTION_RATE(agent, 0.75);
    at(agent, 32.0);
    if macros::is_excute(agent) {
        WorkModule::off_flag(agent.module_accessor, *FIGHTER_STATUS_ATTACK_AIR_FLAG_ENABLE_LANDING);
    }
}

// ---------------------------------------------------------------- bair: Hero's back air
// c05attackairb = Hero's c05attackairb retargeted to Spawn (retarget_anims.py brave -> spawn), axe stance grip
// (axe_grip.py), the end crossfaded into fall_aerial (blend_to_stance --play --end 30:48).
// The axe swings from in front (f12-14) down under him (f15-16), out behind (f17 y4 z-12, f18 y16 z-16) and up
// over his head (f19 y31 z-5) (hit_probe.py). Hero: hit f18-20, landing window 3-47, cancel 48 (ours 44).
// Wind-up f0-15 played in 12 game frames (a bit quicker than Hero's). LR_CHECK_B: knockback goes backward.
unsafe fn bair_h(dmg: f32, kbg: i32, bkb: i32, lag: f32, lvl: i32) -> crate::normals::H {
    let mut h = kick_h(dmg, 36, kbg, 0, bkb, lag, lvl);
    h.attr = "collision_attr_cutup";
    h.snd = *COLLISION_SOUND_ATTR_CUTUP;
    h.reg = *ATTACK_REGION_SWORD;
    h.lr = *ATTACK_LR_CHECK_B;
    h
}
unsafe extern "C" fn game_bair(agent: &mut L2CAgentBase) {
    rate(agent, 0.0, 15.0, 12.0);   // first: frame() can't go back
    at(agent, 3.0);
    if macros::is_excute(agent) {
        WorkModule::on_flag(agent.module_accessor, *FIGHTER_STATUS_ATTACK_AIR_FLAG_ENABLE_LANDING);
    }
    at(agent, 15.0);
    macros::FT_MOTION_RATE(agent, 1.0);
    at(agent, 17.0);
    if macros::is_excute(agent) {
        // axe head = sweetspot (Hero's sword tip 14 dmg), haft + the arc behind him = sourspot
        let sweet = bair_h(14.0, 90, 34, 1.2, *ATTACK_SOUND_LEVEL_L);
        let sour = bair_h(11.0, 90, 30, 1.0, *ATTACK_SOUND_LEVEL_M);
        atk(agent, 0, "havel", sweet, 5.0, 0.0, 4.5, 0.0);
        atk(agent, 1, "havel", sour, 3.5, 0.0, 0.0, 0.0);
        atk(agent, 2, "armr", sour, 3.5, 3.0, 0.0, 0.0);
        crate::normals::line(agent, 3, sour, 4.0, 6.0, -5.0, 5.0, -13.0);
    }
    at(agent, 18.0);
    if macros::is_excute(agent) {
        let sour = bair_h(11.0, 90, 30, 1.0, *ATTACK_SOUND_LEVEL_M);
        crate::normals::line(agent, 3, sour, 4.0, 12.0, -6.0, 16.0, -14.0);
        // low capsule (missed a short opponent once): keeps f17's low sweep behind him out one more frame
        crate::normals::line(agent, 4, sour, 4.0, 5.0, -5.0, 5.0, -13.0);
    }
    at(agent, 19.0);
    if macros::is_excute(agent) {
        // the axe is overhead now: only the axe stays out for this frame
        AttackModule::clear(agent.module_accessor, 2, false);
        AttackModule::clear(agent.module_accessor, 3, false);
        AttackModule::clear(agent.module_accessor, 4, false);
    }
    at(agent, 20.0);
    clear(agent);
    at(agent, 47.0);
    if macros::is_excute(agent) {
        WorkModule::off_flag(agent.module_accessor, *FIGHTER_STATUS_ATTACK_AIR_FLAG_ENABLE_LANDING);
    }
}
unsafe extern "C" fn sound_attackairb(agent: &mut L2CAgentBase) {
    se(agent, 14.0, "se_ganon_swing_l");
    se(agent, 15.0, "vc_ganon_attack07");
}
unsafe extern "C" fn expression_attackairb(agent: &mut L2CAgentBase) { expr(agent, 17.0, true); }
unsafe extern "C" fn sound_attackairf(agent: &mut L2CAgentBase) {
    se(agent, 6.0, "se_ganon_swing_l");
    se(agent, 7.0, "vc_ganon_attack06");
}
unsafe extern "C" fn expression_attackairf(agent: &mut L2CAgentBase) { expr(agent, 8.0, true); }

// ---------------------------------------------------------------- dair: spike sweetspot 15-16, drill 17-30
// A spike that connects sends straight down and ends the move's hitting (no drill afterwards, so the victim isn't
// caught and carried by it). Otherwise the drill's hits link with autolink angle 367 (pulls the victim along with
// the hitbox) every 3 frames, then a last hit launches.
unsafe extern "C" fn game_dair(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 3.0);
    if macros::is_excute(agent) {
        WorkModule::on_flag(agent.module_accessor, *FIGHTER_STATUS_ATTACK_AIR_FLAG_ENABLE_LANDING);
    }
    at(agent, 15.0);
    if macros::is_excute(agent) {
        let h = kick_h(14.0, 270, 85, 0, 25, 1.3, *ATTACK_SOUND_LEVEL_L);
        leg(agent, 0, "l", h, 4.5);
        leg(agent, 2, "r", h, 4.5);
    }
    at(agent, 17.0);
    clear(agent);
    let spiked = AttackModule::is_infliction_status(agent.module_accessor, *COLLISION_KIND_MASK_HIT);
    if !spiked {
        let mut f = 17.0;
        while f < 29.0 {
            at(agent, f);
            if macros::is_excute(agent) {
                let h = kick_h(1.5, 367, 100, 30, 0, 0.5, *ATTACK_SOUND_LEVEL_S);
                leg(agent, 0, "l", h, 4.0);
                leg(agent, 2, "r", h, 4.0);
            }
            at(agent, f + 2.0);
            clear(agent);
            f += 3.0;
        }
        at(agent, 29.0);
        if macros::is_excute(agent) {
            let h = kick_h(4.0, 45, 160, 0, 40, 1.2, *ATTACK_SOUND_LEVEL_M);
            atk(agent, 0, "top", h, 6.0, 0.0, 3.0, 8.0);
        }
        at(agent, 31.0);
        clear(agent);
    }
    at(agent, 36.0);
    if macros::is_excute(agent) {
        WorkModule::off_flag(agent.module_accessor, *FIGHTER_STATUS_ATTACK_AIR_FLAG_ENABLE_LANDING);
    }
}
unsafe extern "C" fn sound_attackairlw(agent: &mut L2CAgentBase) {
    se(agent, 13.0, "se_ganon_swing_l");
    se(agent, 14.0, "vc_ganon_attack07");
    se(agent, 18.0, "se_ganon_swing_m");
    se(agent, 24.0, "se_ganon_swing_m");
}
unsafe extern "C" fn expression_attackairlw(agent: &mut L2CAgentBase) { expr(agent, 15.0, true); }

pub fn install(agent: &mut Agent) {
    agent
        .acmd("game_attackairn", game_nair, Low)
        .acmd("effect_attackairn", crate::fx::airn, Low)
        .acmd("sound_attackairn", sound_attackairn, Low)
        .acmd("expression_attackairn", expression_attackairn, Low)
        .acmd("game_attackairf", game_fair, Low)
        .acmd("effect_attackairf", crate::fx::airf, Low)
        .acmd("sound_attackairf", sound_attackairf, Low)
        .acmd("expression_attackairf", expression_attackairf, Low)
        .acmd("game_attackairb", game_bair, Low)
        .acmd("effect_attackairb", crate::fx::airb, Low)
        .acmd("sound_attackairb", sound_attackairb, Low)
        .acmd("expression_attackairb", expression_attackairb, Low)
        .acmd("game_attackairlw", game_dair, Low)
        .acmd("effect_attackairlw", crate::fx::airlw, Low)
        .acmd("sound_attackairlw", sound_attackairlw, Low)
        .acmd("expression_attackairlw", expression_attackairlw, Low);
}
