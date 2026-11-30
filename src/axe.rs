//! The axe = Ganon's sword article (model/sword/c00 is the axe), hanging on HaveL. Every motion keeps HaveL in
//! Spawn's right hand: SC2/SFV attacks carry SC2's own axe track, all other motions were re-gripped with
//! tools/smash/axe_grip.py (the stance grip). So the axe is kept out all the time, generated again whenever it is
//! gone (Ganon's taunt removes / regenerates his sword itself; that's fine), and only taken away while:
//!   - an MK11 motion plays (Spawn's MK11 moves: the axe vanishes, then returns),
//!   - he is KO'd / waiting to respawn / in his Final Smash (the body is hidden or replaced).
use smash::{app::{lua_bind::*, *}, hash40, lib::lua_const::*, lua2cpp::*, phx::{Hash40, Vector3f}};
use smashline::*;

/// Motions without the axe: the MK11 ground side-B (Unholy Veil) and the MK11 down-B (ground rise + punch, air
/// down-punch).
pub const AXELESS_MOTIONS: &[&str] =
    &["special_s_start", "special_s", "special_lw", "special_air_lw", "special_air_lw_end"];
/// Motions that lose the axe from a frame on (none now; the old held down-B throw used it)
pub const AXELESS_FROM: &[(&str, f32)] = &[];

/// the axe was taken away by an MK11 move (not by a KO etc.): flash when it comes back
static mut MK11_GONE: [bool; 8] = [false; 8];
/// the return flash: effect handles + frames left
static mut FLASH: [([u32; 2], i32); 8] = [([0; 2], 0); 8];
const FLASH_FRAMES: i32 = 14;
const GREEN: (f32, f32, f32) = (0.25, 1.0, 0.2);
/// the axe-return flash is switched off
const RETURN_FLASH: bool = false;

unsafe fn entry(boma: *mut BattleObjectModuleAccessor) -> usize {
    WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize % 8
}

unsafe fn flash_on(boma: *mut BattleObjectModuleAccessor) {
    let e = entry(boma);
    flash_off(boma);
    let zero = Vector3f { x: 0.0, y: 0.0, z: 0.0 };
    let mut h = [0u32; 2];
    for (k, (name, size)) in [("ganon_engokua_catch", 0.9), ("ganon_majinken", 0.45)].iter().enumerate() {
        h[k] = EffectModule::req_follow(boma, Hash40::new(name), Hash40::new("haver"), &zero, &zero, *size, true, 0,
                                        0, 0, 0, 0, false, false) as u32;
        EffectModule::set_rgb(boma, h[k], GREEN.0, GREEN.1, GREEN.2);
    }
    FLASH[e] = (h, FLASH_FRAMES);
}

unsafe fn flash_off(boma: *mut BattleObjectModuleAccessor) {
    let e = entry(boma);
    for h in FLASH[e].0 {
        if h != 0 {
            EffectModule::kill(boma, h, false, false);
        }
    }
    FLASH[e] = ([0; 2], 0);
}

unsafe fn axe_hidden(boma: *mut BattleObjectModuleAccessor) -> bool {
    let status = StatusModule::status_kind(boma);
    if [*FIGHTER_STATUS_KIND_DEAD, *FIGHTER_STATUS_KIND_STANDBY, *FIGHTER_STATUS_KIND_FINAL].contains(&status) {
        return true;
    }
    let mot = MotionModule::motion_kind(boma);
    if AXELESS_FROM.iter().any(|(m, f)| hash40(m) == mot && MotionModule::frame(boma) >= *f) {
        return true;
    }
    AXELESS_MOTIONS.iter().any(|m| hash40(m) == mot)
}

unsafe extern "C" fn axe_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let sword = *FIGHTER_GANON_GENERATE_ARTICLE_SWORD;
    let has = ArticleModule::is_exist(boma, sword);
    let e = entry(boma);
    if FLASH[e].1 > 0 {
        FLASH[e].1 -= 1;
        if FLASH[e].1 == 0 {
            flash_off(boma);
        }
    }
    if axe_hidden(boma) {
        let status = StatusModule::status_kind(boma);
        let ko = [*FIGHTER_STATUS_KIND_DEAD, *FIGHTER_STATUS_KIND_STANDBY, *FIGHTER_STATUS_KIND_FINAL].contains(&status);
        MK11_GONE[e] = !ko;
        if ko && FLASH[e].1 > 0 {
            flash_off(boma);
        }
        if has {
            ArticleModule::remove_exist(boma, sword, ArticleOperationTarget(0));
        }
    } else if !has {
        ArticleModule::generate_article(boma, sword, false, -1);
        if MK11_GONE[e] && RETURN_FLASH {
            // the axe returns after an MK11 move (green hellfire flash; switched off)
            flash_on(boma);
        }
        MK11_GONE[e] = false;
    } else {
        // the article also carries Simon's whip (air side-B, whip.rs): keep it on whip_idle (whip hidden) except
        // during the whip move and Ganon's down taunt (which animates the article itself)
        let mot = MotionModule::motion_kind(boma);
        let taunt = mot == hash40("appeal_lw_l") || mot == hash40("appeal_lw_r");
        if !crate::whip::is_whip_motion(mot) && !taunt
            && ArticleModule::motion_kind(boma, sword, ArticleOperationTarget(0)) != hash40("whip_idle")
        {
            ArticleModule::change_motion(boma, sword, Hash40::new("whip_idle"), false, 0.0);
        }
    }
}

pub fn install(agent: &mut Agent) {
    agent.on_line(Main, axe_frame);
}
