//! Ground normals: jab 1-2-3 (Night Stalker Flurry), F-tilt 1-2 (Dread Lancer), D-tilt (crouching kick, pop-up),
//! U-tilt (Necro Rage), F-smash (Malignant Cyclone: stun then heavy hit), U-smash (Hell Spiral), D-smash (Shadow
//! Spinner), dash attack (66K). Press-again strings (jab, F-tilt) are in strings.rs.
//!
//! Strike frames (motion frames, from hit_probe.py; the SC2 README's active frames in brackets):
//!   jab1 axe 13-16 [13-15]   jab2 axe 18-20 [18-23]   jab3 axe chop 30-34 [31-35]
//!   ftilt 6B axe thrust 13-15 [14-15]; 6B,B axe 18-21 [18-21]   dtilt left foot sweep 12-15 [14-16]
//!   utilt axe arc 18-21 [18-20]   fsmash axe chop 15-17 [16-18], left-hand sweep 47-50 [27-29 of m348]
//!   usmash rising spiral 16-24 [16-24]
//!   dsmash right leg sweeps front 15-22 then behind 23-27 [16-21]; left leg front 28-32 [28-33]
//!          (hit 1 also has front + back hitboxes at foot height from 15, so both sides are hit at once)
//!   dash attack right axe kick 22-27 [24-29]
//! Smash-attack holds sit on the frames the charge motions are built from (sc2_moves.py CHARGE: fsmash 11,
//! usmash 8, dsmash 6).
//! Effects: only Smash's common dust / charge sparkle for now (the sword trails etc. didn't look good).
use smash::{app::{lua_bind::*, sv_animcmd::*}, lib::lua_const::*, lua2cpp::*, phx::*};
use smash_script::*;
use smashline::{Priority::*, *};

/// A hitbox's numbers: damage, angle, knockback growth / fixed / base, hitlag multiplier, effect, sound level, sound
/// kind, region, and left/right check.
#[derive(Clone, Copy)]
pub struct H {
    pub dmg: f32,
    pub ang: u64,
    pub kbg: i32,
    pub fkb: i32,
    pub bkb: i32,
    pub lag: f32,
    pub attr: &'static str,
    pub lvl: i32,
    pub snd: i32,
    pub reg: i32,
    pub lr: i32,
}

pub unsafe fn axe_h(dmg: f32, ang: u64, kbg: i32, fkb: i32, bkb: i32, lag: f32, lvl: i32) -> H {
    H { dmg, ang, kbg, fkb, bkb, lag, attr: "collision_attr_cutup", lvl, snd: *COLLISION_SOUND_ATTR_CUTUP,
        reg: *ATTACK_REGION_SWORD, lr: *ATTACK_LR_CHECK_F }
}

pub unsafe fn kick_h(dmg: f32, ang: u64, kbg: i32, fkb: i32, bkb: i32, lag: f32, lvl: i32) -> H {
    H { dmg, ang, kbg, fkb, bkb, lag, attr: "collision_attr_normal", lvl, snd: *COLLISION_SOUND_ATTR_KICK,
        reg: *ATTACK_REGION_KICK, lr: *ATTACK_LR_CHECK_F }
}

/// One hitbox on `bone` at offset (x, y, z) in that bone's space ("top": x side, y up, z forward).
/// Axe hitboxes (CUTUP) hit silently here: hitsnd.rs plays the SC2 slash when one hits.
pub unsafe fn atk(agent: &mut L2CAgentBase, id: u64, bone: &str, h: H, size: f32, x: f32, y: f32, z: f32) {
    let snd = crate::hitsnd::note(agent, h.lvl, h.snd);
    macros::ATTACK(agent, id, 0, Hash40::new(bone), h.dmg, h.ang, h.kbg, h.fkb, h.bkb, size, x, y, z, None, None, None,
                   h.lag, 1.0, *ATTACK_SETOFF_KIND_ON, h.lr, false, 0, 0.0, 0, false, false, false, false, true,
                   *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false,
                   Hash40::new(h.attr), h.lvl, snd, h.reg);
}

/// A capsule on "top" from (0, y, z) to (0, y2, z2).
pub unsafe fn line(agent: &mut L2CAgentBase, id: u64, h: H, size: f32, y: f32, z: f32, y2: f32, z2: f32) {
    let snd = crate::hitsnd::note(agent, h.lvl, h.snd);
    macros::ATTACK(agent, id, 0, Hash40::new("top"), h.dmg, h.ang, h.kbg, h.fkb, h.bkb, size, 0.0, y, z, Some(0.0),
                   Some(y2), Some(z2), h.lag, 1.0, *ATTACK_SETOFF_KIND_ON, h.lr, false, 0, 0.0, 0, false, false, false,
                   false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL,
                   false, Hash40::new(h.attr), h.lvl, snd, h.reg);
}

/// The axe: head (HaveL +4.5 Y; the mesh's head spans Y 2..7, 6.6 wide) and haft (grip).
pub unsafe fn axe(agent: &mut L2CAgentBase, id: u64, h: H, head: f32) {
    atk(agent, id, "havel", h, head, 0.0, 4.5, 0.0);
    atk(agent, id + 1, "havel", h, head * 0.75, 0.0, 0.0, 0.0);
}

/// A leg: foot (knee +5.5 X, Spawn's shin is 5.74) and shin (knee +2 X).
pub unsafe fn leg(agent: &mut L2CAgentBase, id: u64, side: &str, h: H, foot: f32) {
    let knee = if side == "l" { "kneel" } else { "kneer" };
    atk(agent, id, knee, h, foot, 5.5, 0.0, 0.0);
    atk(agent, id + 1, knee, h, foot * 0.8, 2.0, 0.0, 0.0);
}

/// From motion frame `a`, play motion frames a..b in `g` game frames.
pub unsafe fn rate(agent: &mut L2CAgentBase, a: f32, b: f32, g: f32) {
    frame(agent.lua_state_agent, a);
    macros::FT_MOTION_RATE_RANGE(agent, a, b, g);
}

pub unsafe fn at(agent: &mut L2CAgentBase, f: f32) {
    frame(agent.lua_state_agent, f);
}

pub unsafe fn clear(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        AttackModule::clear_all(agent.module_accessor);
    }
}

pub unsafe fn se(agent: &mut L2CAgentBase, f: f32, name: &str) {
    frame(agent.lua_state_agent, f);
    if macros::is_excute(agent) {
        macros::PLAY_SE(agent, Hash40::new(name));
    }
}

/// Expression: slope, no-hit rumble just before the hit, hit rumble on it.
pub unsafe fn expr(agent: &mut L2CAgentBase, hit: f32, strong: bool) {
    if macros::is_excute(agent) {
        slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE, *SLOPE_STATUS_LR);
    }
    frame(agent.lua_state_agent, (hit - 2.0).max(1.0));
    if macros::is_excute(agent) {
        ControlModule::set_rumble(agent.module_accessor, Hash40::new(if strong { "rbkind_nohitl" } else { "rbkind_nohitm" }), 0, false, 0x50000000);
    }
    frame(agent.lua_state_agent, hit);
    if macros::is_excute(agent) {
        macros::RUMBLE_HIT(agent, Hash40::new(if strong { "rbkind_slashl" } else { "rbkind_attackm" }), 0);
    }
}

// ---------------------------------------------------------------- jab 1-2-3 (Night Stalker Flurry)

unsafe extern "C" fn game_attack11(agent: &mut L2CAgentBase) {
    // jab 1 = SC2 "A" (m58, was 6A m228): a flat axe slash from behind him across the front, axe head
    // at y 18-20, z 9-14 on f10-11, out to his side f12-13 (hit_probe.py); SC2 active 10-12
    rate(agent, 0.0, 10.0, 5.0);   // a bit quicker start (was 7)
    at(agent, 10.0);
    macros::FT_MOTION_RATE(agent, 1.0);
    if macros::is_excute(agent) {
        // low knockback: the victim must still be in reach of jab 2 / 3
        // v2 jab combo: BKB 28 = ~13 f hitstun, jab 2 lands 10 f after this hit (was 15: the combo dropped)
        let h = axe_h(3.5, 361, 20, 0, 28, 1.0, *ATTACK_SOUND_LEVEL_S);
        axe(agent, 0, h, 4.0);
        line(agent, 2, h, 3.5, 18.0, 5.0, 19.0, 13.0);
        // low capsule (missed small characters): covers y 6.5-13.5 in front, so the hit spans y 6.5-22.5
        line(agent, 3, h, 3.5, 10.0, 6.0, 10.0, 12.0);
    }
    at(agent, 13.0);
    clear(agent);
    rate(agent, 13.0, 49.0, 28.0);  // smoother, a bit slower (was 20 = 1.8x, choppy)
}
unsafe extern "C" fn sound_attack11(agent: &mut L2CAgentBase) { se(agent, 9.0, "se_ganon_swing_s"); }
unsafe extern "C" fn expression_attack11(agent: &mut L2CAgentBase) { expr(agent, 10.0, false); }

unsafe extern "C" fn game_attack12(agent: &mut L2CAgentBase) {
    // the axe sweeps round from his side and reaches the front on f19 (z 9), holds there f20-21, at y 15-16
    // (hit_probe.py): active 19-21 (was 18-20 with the capsule at y 10-12, below the axe)
    rate(agent, 0.0, 19.0, 7.0);    // v2 jab combo: 7 (v1 9 let jab 1's hitstun run out; 6 was choppy)
    at(agent, 19.0);
    macros::FT_MOTION_RATE(agent, 1.0);
    if macros::is_excute(agent) {
        // v2 jab combo: BKB 36 = ~16 f hitstun, jab 3 lands 14 f after this hit (was 20)
        let h = axe_h(3.5, 361, 20, 0, 36, 1.0, *ATTACK_SOUND_LEVEL_M);
        axe(agent, 0, h, 4.0);
        line(agent, 2, h, 3.5, 14.0, 5.0, 16.0, 12.0);
        // low capsule (jab 2 missed small characters too): y 5.5-12.5 in front, the hit spans y 5.5-19.5
        line(agent, 3, h, 3.5, 9.0, 6.0, 9.0, 12.0);
    }
    at(agent, 22.0);
    clear(agent);
    rate(agent, 22.0, 70.0, 31.0);  // was 24 (2x)
}
unsafe extern "C" fn sound_attack12(agent: &mut L2CAgentBase) { se(agent, 17.0, "se_ganon_swing_m"); }
unsafe extern "C" fn expression_attack12(agent: &mut L2CAgentBase) { expr(agent, 19.0, false); }

unsafe extern "C" fn game_attack13(agent: &mut L2CAgentBase) {
    // overhead chop: the axe is still up and behind on f30 (y 29), comes down through the front f31-34 (z 11-15,
    // y 24 -> 5; hit_probe.py): active 31-34 (was 30-33), the capsule along the chop's arc
    rate(agent, 0.0, 31.0, 11.0);   // v2 jab combo: 11 (v1 14 let jab 2's hitstun run out)   // smoother, a bit slower: was 10 (3x)
    at(agent, 31.0);
    macros::FT_MOTION_RATE(agent, 1.0);
    if macros::is_excute(agent) {
        let h = axe_h(7.0, 45, 110, 0, 50, 1.2, *ATTACK_SOUND_LEVEL_L);
        axe(agent, 0, h, 5.0);
        line(agent, 2, h, 4.0, 6.0, 6.0, 16.0, 14.0);
    }
    at(agent, 35.0);
    clear(agent);
    rate(agent, 35.0, 76.0, 31.0);  // was 24 (1.75x)
}
unsafe extern "C" fn sound_attack13(agent: &mut L2CAgentBase) {
    se(agent, 28.0, "se_ganon_swing_l");
    se(agent, 29.0, "vc_ganon_attack05");
}
unsafe extern "C" fn expression_attack13(agent: &mut L2CAgentBase) { expr(agent, 31.0, true); }

// ---------------------------------------------------------------- F-tilt 1-2: Dread Lancer
// The 6B thrust rises to head height in the animation; the hitbox is a level capsule (y 9-12) so it hits small
// fighters too. Hit 1's fixed knockback gives 20 frames of hitstun; hit 2 (if attack is pressed again) lands about
// 14 game frames later, so it links.

unsafe extern "C" fn game_attacks3(agent: &mut L2CAgentBase) {
    rate(agent, 0.0, 13.0, 9.0);
    at(agent, 13.0);
    macros::FT_MOTION_RATE(agent, 1.0);
    if macros::is_excute(agent) {
        let h = axe_h(6.0, 70, 100, 50, 0, 1.0, *ATTACK_SOUND_LEVEL_M);
        axe(agent, 0, h, 3.5);
        line(agent, 2, h, 3.5, 9.5, 5.0, 11.5, 15.0);
    }
    at(agent, 16.0);
    clear(agent);
    rate(agent, 16.0, 51.0, 20.0);
}
unsafe extern "C" fn sound_attacks3(agent: &mut L2CAgentBase) { se(agent, 12.0, "se_ganon_swing_m"); }
unsafe extern "C" fn expression_attacks3(agent: &mut L2CAgentBase) { expr(agent, 13.0, false); }

unsafe extern "C" fn game_attacks3s2(agent: &mut L2CAgentBase) {
    rate(agent, 0.0, 18.0, 8.0);
    at(agent, 18.0);
    macros::FT_MOTION_RATE(agent, 1.0);
    if macros::is_excute(agent) {
        // hit 2 lunges ~21 units (1.6x SC2's) and reaches further than hit 1
        let h = axe_h(11.0, 361, 95, 0, 40, 1.2, *ATTACK_SOUND_LEVEL_L);
        axe(agent, 0, h, 5.0);
        line(agent, 2, h, 4.0, 9.0, 5.0, 11.0, 18.0);
    }
    at(agent, 22.0);
    clear(agent);
    rate(agent, 22.0, 67.0, 22.0);
}
unsafe extern "C" fn sound_attacks3s2(agent: &mut L2CAgentBase) {
    se(agent, 16.0, "se_ganon_swing_l");
    se(agent, 17.0, "vc_ganon_attack06");
}
unsafe extern "C" fn expression_attacks3s2(agent: &mut L2CAgentBase) { expr(agent, 18.0, true); }

// ---------------------------------------------------------------- D-tilt: crouching kick, pops up for a follow-up
// One steady speed (0.6 game frames per motion frame) instead of fast / normal / fast phases.

unsafe extern "C" fn game_attacklw3(agent: &mut L2CAgentBase) {
    macros::FT_MOTION_RATE(agent, 0.6);
    at(agent, 12.0);
    if macros::is_excute(agent) {
        let h = kick_h(7.0, 80, 40, 0, 60, 1.0, *ATTACK_SOUND_LEVEL_M);
        leg(agent, 0, "l", h, 4.0);
    }
    at(agent, 17.0);
    clear(agent);
}
unsafe extern "C" fn sound_attacklw3(agent: &mut L2CAgentBase) { se(agent, 10.0, "se_ganon_swing_m"); }
unsafe extern "C" fn expression_attacklw3(agent: &mut L2CAgentBase) { expr(agent, 12.0, false); }

// ---------------------------------------------------------------- U-tilt: Necro Rage (axe arc front -> overhead)

unsafe extern "C" fn game_attackhi3(agent: &mut L2CAgentBase) {
    rate(agent, 0.0, 18.0, 11.0);
    at(agent, 18.0);
    macros::FT_MOTION_RATE(agent, 1.0);
    if macros::is_excute(agent) {
        let h = axe_h(14.0, 88, 90, 0, 45, 1.2, *ATTACK_SOUND_LEVEL_L);
        axe(agent, 0, h, 5.0);
        atk(agent, 2, "top", h, 4.5, 0.0, 18.0, 5.0);
    }
    at(agent, 22.0);
    clear(agent);
    rate(agent, 22.0, 66.0, 24.0);
}
unsafe extern "C" fn sound_attackhi3(agent: &mut L2CAgentBase) {
    se(agent, 16.0, "se_ganon_swing_l");
    se(agent, 17.0, "vc_ganon_attack07");
}
unsafe extern "C" fn expression_attackhi3(agent: &mut L2CAgentBase) { expr(agent, 18.0, true); }

// ---------------------------------------------------------------- F-smash: Malignant Cyclone
// Charge holds at frame 11 (axe raised) so the chop plays after release; hit 1 (15-17) paralyses with fixed
// knockback (20 frames of hitstun after the freeze), then one steady speed to the end: hit 2 (47-50) lands ~19
// game frames after hit 1. The two SC2 motions are now crossfaded (they were a hard cut).

unsafe extern "C" fn game_attacks4(agent: &mut L2CAgentBase) {
    at(agent, 11.0);
    if macros::is_excute(agent) {
        WorkModule::on_flag(agent.module_accessor, *FIGHTER_STATUS_ATTACK_FLAG_START_SMASH_HOLD);
    }
    // hit 1 = the chop: the axe is overhead on f15 (y 24, z -1), in front but still head-high on f16 (y 23, z 11),
    // down through the front f17-18 (y 15 -> 9; hit_probe.py): active 17-18 (15-17 and 16-18 both hit before the
    // chop came down)
    at(agent, 17.0);
    if macros::is_excute(agent) {
        let mut h = axe_h(5.0, 70, 100, 50, 0, 1.5, *ATTACK_SOUND_LEVEL_M);   // hitlag x1.5 (x2 too much, x1 too little)
        h.attr = "collision_attr_paralyze";
        axe(agent, 0, h, 5.0);
        line(agent, 2, h, 4.0, 8.0, 5.0, 12.0, 11.0);
    }
    at(agent, 19.0);
    clear(agent);
    macros::FT_MOTION_RATE(agent, 0.55);
    at(agent, 47.0);
    if macros::is_excute(agent) {
        // the sweep circles him (front -> side -> behind): body hitboxes too, so an opponent he travelled past
        // during the cyclone is still hit (travel between the hits is now 60%)
        let mut h = axe_h(19.0, 40, 98, 0, 40, 1.3, *ATTACK_SOUND_LEVEL_L);
        h.lr = *ATTACK_LR_CHECK_POS;
        axe(agent, 0, h, 5.0);
        line(agent, 2, h, 4.0, 6.0, 5.0, 8.0, 13.0);
        line(agent, 3, h, 5.0, 8.0, -6.0, 8.0, 4.0);
    }
    at(agent, 51.0);
    clear(agent);
}
unsafe extern "C" fn sound_attacks4(agent: &mut L2CAgentBase) {
    at(agent, 11.0);
    if macros::is_excute(agent) {
        macros::STOP_SE(agent, Hash40::new("se_common_smash_start"));
    }
    se(agent, 13.0, "se_ganon_smash_s01");
    se(agent, 44.0, "se_ganon_swing_ll");
    se(agent, 45.0, "vc_ganon_attack08");
}
unsafe extern "C" fn expression_attacks4(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        ItemModule::set_have_item_visibility(agent.module_accessor, false, 0);
    }
    expr(agent, 47.0, true);
}

// ---------------------------------------------------------------- U-smash: Hell Spiral (rising spiral)
// Faster than before: hit on game frame ~11 without charge (was 16), ~20 fewer frames of end lag.

/// Angled version v2 (forward only; v1 tilted about the floor point, so his body drifted ~14 units off his
/// real position, and travelled too little): attack_hi4_f leans the pose HI4_TILT deg forward about his HIP
/// (v3: angle_anim.py --pivot hip --rates .. --travel-ease out, eased in GAME time f8-18, out f34-48) and travels +20
/// units on Trans over f9-46, 15 of them by the apex (f25) (real position, the body stays over it); plays a bit
/// slower than the straight one (rise 7 game frames, descent 40). The "top" hitboxes are rotated about the hip at
/// their frames (f16 set: 21.8 deg about hip y 12.3; f20 set: 25 deg about y 28); the axe ones follow the bone.
/// Attack_hi4_b is unused.
const HI4_TILT: f32 = 25.0;

unsafe fn hi4_top(agent: &mut L2CAgentBase, id: u64, h: H, size: f32, y: f32, z: f32, tilt: f32, piv: f32) {
    let (s_, c) = tilt.to_radians().sin_cos();
    let y = y - piv;
    atk(agent, id, "top", h, size, 0.0, piv + y * c - z * s_, y * s_ + z * c);
}

/// rise = game frames for motion f8-16, fall = game frames for the descent f25-85 (forward v3: 7 / 40;
/// MUST match angle_anim.py --rates 0:8=5,8:16=7,25:85=40 used to build c04attackhi4f)
unsafe fn hi4(agent: &mut L2CAgentBase, hold: bool, tilt: f32, rise: f32, fall: f32) {
    rate(agent, 0.0, 8.0, 5.0);
    at(agent, 8.0);
    if hold && macros::is_excute(agent) {
        WorkModule::on_flag(agent.module_accessor, *FIGHTER_STATUS_ATTACK_FLAG_START_SMASH_HOLD);
    }
    rate(agent, 8.0, 16.0, rise);
    at(agent, 16.0);
    macros::FT_MOTION_RATE(agent, 1.0);
    if macros::is_excute(agent) {
        let h = axe_h(18.0, 88, 92, 0, 38, 1.2, *ATTACK_SOUND_LEVEL_L);
        axe(agent, 0, h, 5.0);
        hi4_top(agent, 2, h, 5.5, 12.0, 2.0, tilt * 0.872, 12.3);
        hi4_top(agent, 3, h, 5.5, 21.0, 0.0, tilt * 0.872, 12.3);
    }
    at(agent, 20.0);
    if macros::is_excute(agent) {
        let h = axe_h(14.0, 88, 90, 0, 35, 1.0, *ATTACK_SOUND_LEVEL_M);
        axe(agent, 0, h, 4.5);
        hi4_top(agent, 2, h, 5.0, 22.0, 0.0, tilt, 28.0);
        hi4_top(agent, 3, h, 5.0, 30.0, -1.0, tilt, 28.0);
    }
    at(agent, 25.0);
    clear(agent);
    // the descent at 0.53 (came down too quickly); motion_list cancel frame 70 keeps the end lag as before
    rate(agent, 25.0, 85.0, fall);
}

unsafe extern "C" fn game_attackhi4(agent: &mut L2CAgentBase) {
    hi4(agent, true, 0.0, 5.0, 32.0);
}
/// the angled motions only start once the hold is over (swapped in at ATTACK_HI4's first frame): no hold flag
unsafe extern "C" fn game_attackhi4f(agent: &mut L2CAgentBase) {
    hi4(agent, false, HI4_TILT, 7.0, 40.0);
}
unsafe extern "C" fn game_attackhi4b(agent: &mut L2CAgentBase) {
    hi4(agent, false, -HI4_TILT, 5.0, 32.0);
}

static mut HI4_PICKED: [bool; 8] = [false; 8];

/// ATTACK_HI4's first frame: stick forward -> the angled Hell Spiral, at the same frame (back: not allowed)
unsafe extern "C" fn hi4_angle(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let e = WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize % 8;
    if StatusModule::status_kind(boma) != *FIGHTER_STATUS_KIND_ATTACK_HI4 {
        HI4_PICKED[e] = false;
        return;
    }
    if HI4_PICKED[e] || MotionModule::motion_kind(boma) != smash::hash40("attack_hi4") {
        return;
    }
    HI4_PICKED[e] = true;
    let fwd = ControlModule::get_stick_x(boma) * PostureModule::lr(boma);
    if fwd > 0.5 {
        let f = MotionModule::frame(boma);
        MotionModule::change_motion(boma, Hash40::new("attack_hi4_f"), f, 1.0, false, 0.0, false, false);
    }
}

unsafe extern "C" fn sound_attackhi4(agent: &mut L2CAgentBase) {
    at(agent, 8.0);
    if macros::is_excute(agent) {
        macros::STOP_SE(agent, Hash40::new("se_common_smash_start"));
    }
    se(agent, 13.0, "se_ganon_smash_l01");
    se(agent, 14.0, "vc_ganon_attack08");
}
unsafe extern "C" fn expression_attackhi4(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        ItemModule::set_have_item_visibility(agent.module_accessor, false, 0);
    }
    expr(agent, 16.0, true);
}

// ---------------------------------------------------------------- D-smash: Shadow Spinner (two leg sweeps)
// Hit 1 stays out for the right leg's whole circle (front 15-22, behind 23-27) and launches away from Spawn on
// either side; hit 2 is the left leg in front.

unsafe extern "C" fn game_attacklw4(agent: &mut L2CAgentBase) {
    rate(agent, 0.0, 6.0, 6.0);
    at(agent, 6.0);
    if macros::is_excute(agent) {
        WorkModule::on_flag(agent.module_accessor, *FIGHTER_STATUS_ATTACK_FLAG_START_SMASH_HOLD);
    }
    rate(agent, 6.0, 15.0, 8.0);
    at(agent, 15.0);
    macros::FT_MOTION_RATE(agent, 1.0);
    if macros::is_excute(agent) {
        // front and behind from the same frame (behind came too late); the leg keeps hitting on its way round
        let mut h = kick_h(15.0, 30, 90, 0, 35, 1.0, *ATTACK_SOUND_LEVEL_L);
        h.lr = *ATTACK_LR_CHECK_POS;
        leg(agent, 0, "r", h, 4.5);
        atk(agent, 2, "top", h, 4.5, 0.0, 4.0, 11.0);
        atk(agent, 3, "top", h, 4.5, 0.0, 4.0, -11.0);
    }
    at(agent, 23.0);
    if macros::is_excute(agent) {
        AttackModule::clear(agent.module_accessor, 2, false);
        AttackModule::clear(agent.module_accessor, 3, false);
    }
    at(agent, 28.0);
    if macros::is_excute(agent) {
        AttackModule::clear_all(agent.module_accessor);
        let h = kick_h(17.0, 32, 92, 0, 38, 1.0, *ATTACK_SOUND_LEVEL_L);
        leg(agent, 0, "l", h, 4.5);
    }
    at(agent, 33.0);
    clear(agent);
    rate(agent, 33.0, 88.0, 30.0);
}
unsafe extern "C" fn sound_attacklw4(agent: &mut L2CAgentBase) {
    at(agent, 6.0);
    if macros::is_excute(agent) {
        macros::STOP_SE(agent, Hash40::new("se_common_smash_start"));
    }
    se(agent, 14.0, "se_ganon_smash_l02");
    se(agent, 15.0, "vc_ganon_attack07");
    se(agent, 27.0, "se_ganon_swing_l");
}
unsafe extern "C" fn expression_attacklw4(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        ItemModule::set_have_item_visibility(agent.module_accessor, false, 0);
    }
    expr(agent, 15.0, true);
}

// smash charge: Smash's standard smoke + sparkle, on the axe instead of Ganon's sword bone
unsafe extern "C" fn effect_charge(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 5.0);
    loop {
        if macros::is_excute(agent) {
            macros::FOOT_EFFECT(agent, Hash40::new("sys_run_smoke"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 1, 15, 0, 0, 0, 0, 0, false);
        }
        wait(agent.lua_state_agent, 5.0);
        if macros::is_excute(agent) {
            macros::EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("havel"), 0, 5, 0, 0, 0, 0, 1, 4, 4, 4, 0, 0, 0, true);
        }
    }
}

// ---------------------------------------------------------------- dash attack: 66K (downward axe kick)
// One steady speed (0.65) instead of fast / normal / fast phases: hit on game frame ~14.

unsafe extern "C" fn game_attackdash(agent: &mut L2CAgentBase) {
    macros::FT_MOTION_RATE(agent, 0.65);
    at(agent, 22.0);
    if macros::is_excute(agent) {
        let h = kick_h(13.0, 60, 80, 0, 60, 1.1, *ATTACK_SOUND_LEVEL_L);
        leg(agent, 0, "r", h, 4.5);
    }
    at(agent, 25.0);
    if macros::is_excute(agent) {
        let h = kick_h(9.0, 60, 75, 0, 50, 1.0, *ATTACK_SOUND_LEVEL_M);
        leg(agent, 0, "r", h, 4.0);
    }
    at(agent, 29.0);
    clear(agent);
}
unsafe extern "C" fn sound_attackdash(agent: &mut L2CAgentBase) {
    se(agent, 19.0, "se_ganon_swing_l");
    se(agent, 20.0, "vc_ganon_attack06");
}
unsafe extern "C" fn expression_attackdash(agent: &mut L2CAgentBase) { expr(agent, 22.0, true); }

pub fn install(agent: &mut Agent) {
    agent
        .acmd("game_attack11", game_attack11, Low)
        .acmd("effect_attack11", crate::fx::attack11, Low)
        .acmd("sound_attack11", sound_attack11, Low)
        .acmd("expression_attack11", expression_attack11, Low)
        .acmd("game_attack12", game_attack12, Low)
        .acmd("effect_attack12", crate::fx::attack12, Low)
        .acmd("sound_attack12", sound_attack12, Low)
        .acmd("expression_attack12", expression_attack12, Low)
        .acmd("game_attack13", game_attack13, Low)
        .acmd("effect_attack13", crate::fx::attack13, Low)
        .acmd("sound_attack13", sound_attack13, Low)
        .acmd("expression_attack13", expression_attack13, Low)
        .acmd("game_attacks3", game_attacks3, Low)
        .acmd("effect_attacks3", crate::fx::attacks3, Low)
        .acmd("sound_attacks3", sound_attacks3, Low)
        .acmd("expression_attacks3", expression_attacks3, Low)
        .acmd("game_attacks3s2", game_attacks3s2, Low)
        .acmd("effect_attacks3s2", crate::fx::attacks3s2, Low)
        .acmd("sound_attacks3s2", sound_attacks3s2, Low)
        .acmd("expression_attacks3s2", expression_attacks3s2, Low)
        .acmd("game_attacklw3", game_attacklw3, Low)
        .acmd("effect_attacklw3", crate::fx::attacklw3, Low)
        .acmd("sound_attacklw3", sound_attacklw3, Low)
        .acmd("expression_attacklw3", expression_attacklw3, Low)
        .acmd("game_attackhi3", game_attackhi3, Low)
        .acmd("effect_attackhi3", crate::fx::attackhi3, Low)
        .acmd("sound_attackhi3", sound_attackhi3, Low)
        .acmd("expression_attackhi3", expression_attackhi3, Low)
        .acmd("game_attacks4", game_attacks4, Low)
        .acmd("effect_attacks4", crate::fx::attacks4, Low)
        .acmd("sound_attacks4", sound_attacks4, Low)
        .acmd("expression_attacks4", expression_attacks4, Low)
        .acmd("effect_attacks4charge", effect_charge, Low)
        .acmd("game_attackhi4", game_attackhi4, Low)
        .acmd("game_attackhi4f", game_attackhi4f, Low)
        .acmd("game_attackhi4b", game_attackhi4b, Low)
        .acmd("effect_attackhi4f", crate::fx::attackhi4, Low)
        .acmd("effect_attackhi4b", crate::fx::attackhi4, Low)
        .acmd("sound_attackhi4f", sound_attackhi4, Low)
        .acmd("sound_attackhi4b", sound_attackhi4, Low)
        .acmd("expression_attackhi4f", expression_attackhi4, Low)
        .acmd("expression_attackhi4b", expression_attackhi4, Low)
        .on_line(Main, hi4_angle)
        .acmd("effect_attackhi4", crate::fx::attackhi4, Low)
        .acmd("sound_attackhi4", sound_attackhi4, Low)
        .acmd("expression_attackhi4", expression_attackhi4, Low)
        .acmd("effect_attackhi4charge", effect_charge, Low)
        .acmd("game_attacklw4", game_attacklw4, Low)
        .acmd("effect_attacklw4", crate::fx::attacklw4, Low)
        .acmd("sound_attacklw4", sound_attacklw4, Low)
        .acmd("expression_attacklw4", expression_attacklw4, Low)
        .acmd("effect_attacklw4charge", effect_charge, Low)
        .acmd("game_attackdash", game_attackdash, Low)
        .acmd("effect_attackdash", crate::fx::attackdash, Low)
        .acmd("sound_attackdash", sound_attackdash, Low)
        .acmd("expression_attackdash", expression_attackdash, Low);
}
