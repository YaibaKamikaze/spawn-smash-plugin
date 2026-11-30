//! Neutral-B: Necro Blast (SC2), a faster / weaker projectile; hold special to charge it; in the air it is fired
//! downward at an angle and slows his fall.
//!
//! The projectile is a weapon CLONED from Mario's fireball onto Ganon as "necroblast" (Smashline clone_weapon,
//! our own code: use_original_code = false). Its files live under fighter/ganon/{model,motion}/necroblast/c00
//! (tools/smash/orb_model.py: a glowing green orb on the fireball's skeleton; motion = the fireball's "regular").
//! Spawn's animations: tools/smash/necro_build.py (SC2 m98 ground, m96 levitation version lowered to air height).
use smash::{app::{lua_bind::*, *}, hash40, lib::{lua_const::*, L2CValue}, lua2cpp::*, phx::*};
use smash_script::*;
use smashline::{Priority::*, *};
use crate::normals::{atk, H};

/// the article id the clone got (set in install_weapon, before the agents are installed)
static mut NECRO_ID: i32 = -1;

static mut CHARGE: [i32; 8] = [0; 8];
static mut CHARGING: [bool; 8] = [false; 8];
static mut CHARGE_DONE: [bool; 8] = [false; 8];
static mut FIRED: [bool; 8] = [false; 8];
/// charge (0..1) of the shot just fired, read by the projectile when it spawns
static mut SHOT_CHARGE: [f32; 8] = [0.0; 8];
static mut SHOT_AIR: [bool; 8] = [false; 8];
/// hand offset (y, z) override for a shot fired from another move (Up-B Levitate's LV Necro Blast)
static mut SHOT_HAND: [Option<(f32, f32)>; 8] = [None; 8];
/// the shot is Up-B Levitate's (SC2 LV A+B: stronger, slower)
static mut SHOT_LV: [bool; 8] = [false; 8];
const LV_SPEED: f32 = 1.2;
const LV_LIFE: i32 = 110;   // LV_LIFE - LIFE must stay a multiple of FLAME_EVERY (flame relight timing)
const LV_EXTRA_DMG: f32 = 3.0;

const CHARGE_MAX: i32 = 60;
const HOLD_RATE: f32 = 1.0 / 6.0;
// ground (d00specialn, 45 f): gather overhead f6-11 (hold window), hands thrust forward f15
const G_HOLD: (f32, f32) = (6.0, 11.0);
const G_SHOT: f32 = 15.0;
// air (d00specialairn, 37 f): gather f5-11, hands forward / down f12
const A_HOLD: (f32, f32) = (5.0, 11.0);
const A_SHOT: f32 = 12.0;
const AIR_FALL: f32 = 0.6;

// projectile
const SPEED: f32 = 2.1;
/// orb scale: model radius 2.4 x (BASE .. BASE + GROW with charge); v1 (1 .. 1.6) far too small, v2 (2 .. 3) a bit
/// big
const BASE: f32 = 1.5;
const GROW: f32 = 0.75;
/// the orb MODEL alone is drawn smaller than that (a smaller orb, same effects); flames + hitbox keep
/// BASE / GROW
const ORB_BASE: f32 = 1.1;
const ORB_GROW: f32 = 0.55;
/// speed x (1 .. 1 + SPEED_GROW) with charge (charged shots travel faster; 0.6 was not enough)
const SPEED_GROW: f32 = 1.0;
/// where the hands are at the shot (hit_probe.py on the animations), from Spawn's position (y up, z forward)
const G_HAND: (f32, f32) = (13.5, 11.0);   // v5 (ground shot a bit too high; was y 16 = the hands)
const A_HAND: (f32, f32) = (11.0, 9.5);
/// green hellfire: Ganon's flames recoloured (EffectModule::set_rgb), re-lit every FLAME_EVERY frames
const FLAME_EVERY: i32 = 8;
const GREEN: (f32, f32, f32) = (0.25, 1.0, 0.2);
const AIR_ANGLE: f32 = -35.0;
const LIFE: i32 = 70;

unsafe fn entry(boma: *mut BattleObjectModuleAccessor) -> usize {
    WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize % 8
}

unsafe fn sparkle(boma: *mut BattleObjectModuleAccessor, k: i32) {
    let r = |i: i32| (((k * 37 + i * 101) % 17) as f32 / 8.0 - 1.0) * 3.0;
    let pos = Vector3f { x: r(1), y: r(2), z: r(3) };
    let rot = Vector3f { x: 0.0, y: 0.0, z: 0.0 };
    EffectModule::req_follow(boma, Hash40::new("sys_smash_flash_s"), Hash40::new("handl"), &pos, &rot, 1.0, true, 0,
                             0, 0, 0, 0, false, false);
}

// ---------------------------------------------------------------- Spawn: SPECIAL_N
unsafe extern "C" fn special_n_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let e = entry(boma);
    CHARGE[e] = 0;
    CHARGING[e] = false;
    CHARGE_DONE[e] = false;
    FIRED[e] = false;
    if StatusModule::situation_kind(boma) == *SITUATION_KIND_AIR {
        KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_FALL);
        sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, 0.0);
        sv_kinetic_energy!(set_limit_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, AIR_FALL);
        MotionModule::change_motion(boma, Hash40::new("special_air_n"), 0.0, 1.0, false, 0.0, false, false);
    } else {
        KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_MOTION);
        MotionModule::change_motion(boma, Hash40::new("special_n"), 0.0, 1.0, false, 0.0, false, false);
    }
    fighter.sub_shift_status_main(L2CValue::Ptr(special_n_loop as *const () as _))
}

unsafe fn end_charge(boma: *mut BattleObjectModuleAccessor) {
    let e = entry(boma);
    if CHARGING[e] {
        CHARGING[e] = false;
        MotionModule::set_rate(boma, 1.0);
        ControlModule::stop_rumble(boma, true);
    }
}

unsafe extern "C" fn special_n_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let e = entry(boma);
    let air = MotionModule::motion_kind(boma) == hash40("special_air_n");
    let grounded = StatusModule::situation_kind(boma) == *SITUATION_KIND_GROUND;
    if air && grounded {
        end_charge(boma);
        fighter.change_status(FIGHTER_STATUS_KIND_LANDING.into(), false.into());
        return 1.into();
    }
    if !air && !grounded {
        end_charge(boma);
        fighter.change_status(FIGHTER_STATUS_KIND_FALL.into(), false.into());
        return 1.into();
    }
    let f = MotionModule::frame(boma);
    let (h0, h1) = if air { A_HOLD } else { G_HOLD };
    // charge: hold special through the gather = slow motion, like a smash attack hold
    if !CHARGE_DONE[e] && f >= h0 {
        let held = ControlModule::check_button_on(boma, *CONTROL_PAD_BUTTON_SPECIAL);
        if held && f < h1 && CHARGE[e] < CHARGE_MAX {
            if !CHARGING[e] {
                CHARGING[e] = true;
                MotionModule::set_rate(boma, HOLD_RATE);
                SoundModule::play_se(boma, Hash40::new("se_common_smash_start"), true, false, false, false,
                                     enSEType(0));
                ControlModule::set_rumble(boma, Hash40::new("rbkind_smashhold1"), 0, true, 0x50000000);
            }
            if CHARGE[e] % 5 == 0 {
                sparkle(boma, CHARGE[e]);
            }
            CHARGE[e] += 1;
            if CHARGE[e] == CHARGE_MAX {
                ControlModule::set_rumble(boma, Hash40::new("rbkind_smashhold2"), 0, true, 0x50000000);
            }
        } else {
            CHARGE_DONE[e] = true;
            end_charge(boma);
        }
    }
    if !FIRED[e] && f >= (if air { A_SHOT } else { G_SHOT }) {
        FIRED[e] = true;
        SHOT_CHARGE[e] = CHARGE[e] as f32 / CHARGE_MAX as f32;
        SHOT_AIR[e] = air;
        SHOT_HAND[e] = None;
        SHOT_LV[e] = false;
        if NECRO_ID >= 0 {
            ArticleModule::generate_article(boma, NECRO_ID, false, -1);
        }
    }
    if MotionModule::is_end(boma) {
        let st = if air { FIGHTER_STATUS_KIND_FALL } else { FIGHTER_STATUS_KIND_WAIT };
        fighter.change_status(st.into(), false.into());
        return 1.into();
    }
    0.into()
}

/// Up-B Levitate's Necro Blast (SC2 LV A+B): uncharged, fired down at the air angle from `hand` (y, z)
pub unsafe fn fire(boma: *mut BattleObjectModuleAccessor, hand: (f32, f32)) {
    let e = entry(boma);
    // full size / knockback of a charged shot (+ LV_EXTRA_DMG), but slow
    SHOT_CHARGE[e] = 1.0;
    SHOT_AIR[e] = true;
    SHOT_HAND[e] = Some(hand);
    SHOT_LV[e] = true;
    if NECRO_ID >= 0 {
        ArticleModule::generate_article(boma, NECRO_ID, false, -1);
    }
}

unsafe extern "C" fn special_n_exec(_fighter: &mut L2CFighterCommon) -> L2CValue {
    0.into()
}

/// leaving the move mid-charge (hit, ledge, ...): rumble off
unsafe extern "C" fn necro_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let e = entry(boma);
    if CHARGING[e] && StatusModule::status_kind(boma) != *FIGHTER_STATUS_KIND_SPECIAL_N {
        CHARGING[e] = false;
        ControlModule::stop_rumble(boma, true);
    }
}

// ---------------------------------------------------------------- the projectile (ganon_necroblast)
static mut W_VEL: [(f32, f32); 8] = [(0.0, 0.0); 8];
static mut W_LIFE: [i32; 8] = [0; 8];
static mut W_FLAME: [[u32; 2]; 8] = [[0; 2]; 8];
static mut W_SCALE: [f32; 8] = [1.0; 8];
/// flame tilt (deg about the orb's z): the air shot's angle, so its trail points back along the flight
static mut W_TILT: [f32; 8] = [0.0; 8];

unsafe fn owner_of(w: *mut BattleObjectModuleAccessor) -> *mut BattleObjectModuleAccessor {
    let id = WorkModule::get_int(w, *WEAPON_INSTANCE_WORK_ID_INT_LINK_OWNER) as u32;
    sv_battle_object::module_accessor(id)
}

unsafe extern "C" fn w_pre(weapon: &mut L2CWeaponCommon) -> L2CValue {
    StatusModule::init_settings(weapon.module_accessor, SituationKind(*SITUATION_KIND_AIR), *WEAPON_KINETIC_TYPE_NONE,
                                *GROUND_CORRECT_KIND_AIR as u32, GroundCliffCheckKind(0), false, 0, 0, 0, 0);
    0.into()
}

unsafe extern "C" fn w_main(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let w = weapon.module_accessor;
    let owner = owner_of(w);
    let e = entry(owner);
    let lr = PostureModule::lr(owner);
    // spawn at the hands: Spawn's position + the measured hand offset (v1 read joint_global_position("handl"),
    // which put the orb far above him in game)
    let op = *PostureModule::pos(owner);
    let (hy, hz) = SHOT_HAND[e].unwrap_or(if SHOT_AIR[e] { A_HAND } else { G_HAND });
    PostureModule::set_pos(w, &Vector3f { x: op.x + lr * (hz + 3.0), y: op.y + hy, z: op.z });
    PostureModule::set_lr(w, lr);
    PostureModule::update_rot_y_lr(w);
    let c = SHOT_CHARGE[e];
    ModelModule::set_scale(w, ORB_BASE + ORB_GROW * c);
    let sp = if SHOT_LV[e] { LV_SPEED } else { SPEED * (1.0 + SPEED_GROW * c) };
    let (vx, vy) = if SHOT_AIR[e] {
        let a = AIR_ANGLE.to_radians();
        (sp * a.cos() * lr, sp * a.sin())
    } else {
        (sp * lr, 0.0)
    };
    let we = WorkModule::get_int(w, *WEAPON_INSTANCE_WORK_ID_INT_LINK_OWNER) as usize % 8;
    W_VEL[we] = (vx, vy);
    W_LIFE[we] = if SHOT_LV[e] { LV_LIFE } else { LIFE };
    W_FLAME[we] = [0; 2];
    W_SCALE[we] = BASE + GROW * c;
    // the lr turn does NOT mirror the effect rotation (wrong way when facing left): tilt x lr
    W_TILT[we] = if SHOT_AIR[e] { AIR_ANGLE * lr } else { 0.0 };
    MotionModule::change_motion(w, Hash40::new("regular"), 0.0, 1.0, false, 0.0, false, false);
    weapon.fastshift(L2CValue::Ptr(w_loop as *const () as _))
}

unsafe extern "C" fn w_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let w = weapon.module_accessor;
    let we = WorkModule::get_int(w, *WEAPON_INSTANCE_WORK_ID_INT_LINK_OWNER) as usize % 8;
    let (vx, vy) = W_VEL[we];
    let p = *PostureModule::pos(w);
    PostureModule::set_pos(w, &Vector3f { x: p.x + vx, y: p.y + vy, z: p.z });
    let t = LIFE - W_LIFE[we];
    if t % FLAME_EVERY == 0 {
        flames(w, we);
    }
    W_LIFE[we] -= 1;
    let hit = AttackModule::is_infliction_status(w, *COLLISION_KIND_MASK_HIT | *COLLISION_KIND_MASK_SHIELD);
    if W_LIFE[we] <= 0 || hit || GroundModule::is_touch(w, *GROUND_TOUCH_FLAG_ALL as u32) {
        notify_event_msc_cmd!(weapon, Hash40::new_raw(0x199c462b5d));
        return 1.into();
    }
    0.into()
}

/// green hellfire round the orb: Ganon's Flame Choke hand flame + Warlock Punch flame, recoloured, re-lit
unsafe fn flames(w: *mut BattleObjectModuleAccessor, we: usize) {
    let sc = W_SCALE[we];
    let zero = Vector3f { x: 0.0, y: 0.0, z: 0.0 };
    let rot = Vector3f { x: 0.0, y: 0.0, z: W_TILT[we] };
    for (k, (name, size)) in [("ganon_engokua_catch", 1.6), ("ganon_majinken", 0.7)].iter().enumerate() {
        if W_FLAME[we][k] != 0 {
            EffectModule::kill(w, W_FLAME[we][k], false, false);
        }
        let h = EffectModule::req_follow(w, Hash40::new(name), Hash40::new("top"), &zero, &rot, size * sc / 2.0,
                                         true, 0, 0, 0, 0, 0, false, false) as u32;
        EffectModule::set_rgb(w, h, GREEN.0, GREEN.1, GREEN.2);
        W_FLAME[we][k] = h;
    }
}

unsafe extern "C" fn w_end(_weapon: &mut L2CWeaponCommon) -> L2CValue {
    0.into()
}

unsafe extern "C" fn game_regular(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        let owner = owner_of(agent.module_accessor);
        let c = SHOT_CHARGE[entry(owner)];
        let lv = if SHOT_LV[entry(owner)] { LV_EXTRA_DMG } else { 0.0 };
        // charged: more damage / knockback: 6 -> 14 dmg, KBG 60 -> 75, BKB 35 -> 75
        let h = H { dmg: 6.0 + 8.0 * c + lv, ang: 45, kbg: (60.0 + 15.0 * c) as i32, fkb: 0, bkb: (35.0 + 40.0 * c) as i32,
                    lag: 1.0,
                    attr: "collision_attr_magic", lvl: *ATTACK_SOUND_LEVEL_M, snd: *COLLISION_SOUND_ATTR_FIRE,
                    reg: *ATTACK_REGION_ENERGY, lr: *ATTACK_LR_CHECK_F };
        atk(agent, 0, "top", h, 2.2 * (BASE + GROW * c), 0.0, 0.0, 0.0);
        AttackModule::enable_safe_pos(agent.module_accessor);
    }
}

unsafe extern "C" fn no_script(_agent: &mut L2CAgentBase) {}

/// Clone the projectile (must run before any agent is installed).
pub fn install_weapon() {
    let c = smashline::clone_weapon("ganon", "necroblast", *WEAPON_KIND_MARIO_FIREBALL, false);
    unsafe {
        NECRO_ID = c.generate_id;
    }
    Agent::new("ganon_necroblast")
        .status(Pre, 0, w_pre)
        .status(Main, 0, w_main)
        .status(End, 0, w_end)
        .acmd("game_regular", game_regular, Low)
        .acmd("effect_regular", no_script, Low)
        .acmd("sound_regular", no_script, Low)
        .install();
}

pub fn install(agent: &mut Agent) {
    agent
        .status(Main, *FIGHTER_STATUS_KIND_SPECIAL_N, special_n_main)
        .status(Exec, *FIGHTER_STATUS_KIND_SPECIAL_N, special_n_exec)
        .on_line(Main, necro_frame)
        .acmd("game_specialn", no_script, Low)
        .acmd("effect_specialn", crate::fx2::effect_specialn, Low)
        .acmd("sound_specialn", crate::fx2::sound_specialn, Low)
        .acmd("expression_specialn", no_script, Low)
        .acmd("game_specialairn", no_script, Low)
        .acmd("effect_specialairn", crate::fx2::effect_specialairn, Low)
        .acmd("sound_specialairn", crate::fx2::sound_specialairn, Low)
        .acmd("expression_specialairn", no_script, Low);
}
