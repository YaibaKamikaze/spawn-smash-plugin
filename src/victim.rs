//! The opponent's side of side-B (Unholy Veil), driven from SPAWN'S OWN side (v2).
//!
//! How the grab works (read from 13.0.5 main: Ganon's link-event handler, vtable fn 0xAA6990): in SPECIAL_S (0x1dd)
//! a `capture` link event for CATCHED_GANON (0xbe) is accepted, Ganon switches to SPECIAL_S_CATCH (0x1e2) and the
//! victim hangs on his joint. That part already works for Spawn. What breaks his longer move lives in the VICTIM's
//! common code (CATCHED_GANON -> CATCHED_AIR_END_GANON, the victim goes to the latter at once):
//!   - break free: the status lets go when its capture motion ends (timed for Ganon's shorter move);
//!   - knockback: until that motion ends it ignores knockback, then forces Flame Choke's knockdown.
//! v1 hooked those COMMON statuses (every fighter's code, needed NRO Hook) and kept global tables of who Spawn held
//! (stale ids across matches, the port-1 id-0 bug). v2 needs NO hook: every frame of the move, Spawn sets his
//! victim's capture motion himself - rate 0, frame = his special_s frame (the MK11 victim clip, sideb_victim.py),
//! kept short of its end (= no break free) - and from the release frame on he sets it to its end, so the victim's own
//! status exits and the throw's ATTACK_ABS knockback applies. All state is this Spawn's own (per entry, written and
//! read only by him, cleared whenever he isn't in his ground side-B).
use smash::app::{lua_bind::*, sv_battle_object, BattleObjectModuleAccessor};
use smash::hash40;
use smash::lib::lua_const::*;
use smash::lua2cpp::*;
use smashline::*;

const INVALID: u32 = 0x50000000;
/// The opponent this Spawn let go of in the current side-B (from the move script's release frame), per Spawn entry.
static mut RELEASED: [u32; 8] = [INVALID; 8];

/// A live battle object. 0 is a real id (player fighters' ids are their entry ids: P1 = 0).
unsafe fn valid(id: u32) -> bool {
    id != INVALID && sv_battle_object::is_active(id)
}

unsafe fn entry(boma: *mut BattleObjectModuleAccessor) -> usize {
    WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize % 8
}

/// Called by Spawn's move script on its release frame (ATK_HIT_ABS).
pub unsafe fn mark_released(spawn: *mut BattleObjectModuleAccessor, victim: u32) {
    RELEASED[entry(spawn)] = victim;
}

/// Still in Flame Choke's victim statuses (the ones whose capture motion Spawn drives).
unsafe fn in_catched(v: *mut BattleObjectModuleAccessor) -> bool {
    let st = StatusModule::status_kind(v);
    st == *FIGHTER_STATUS_KIND_CATCHED_GANON || st == *FIGHTER_STATUS_KIND_CATCHED_AIR_END_GANON
}

/// Spawn, every frame: drive the held opponent's capture motion during his ground side-B.
unsafe extern "C" fn drive_victim(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let e = entry(boma);
    let mot = MotionModule::motion_kind(boma);
    let lunge = mot == hash40("special_s_start");
    let hit = mot == hash40("special_s");
    if !lunge && !hit {
        RELEASED[e] = INVALID;
        return;
    }
    let me = (*boma).battle_object_id;

    // let go: run the victim's capture motion to its end, so its status exits on its own and the throw launches
    let r = RELEASED[e];
    if hit && r != INVALID {
        if r != me && valid(r) {
            let v = sv_battle_object::module_accessor(r);
            if in_catched(v) {
                MotionModule::set_rate(v, 1.0);
                MotionModule::set_frame(v, MotionModule::end_frame(v), false);
            }
        }
        return;
    }

    // held: the opponent whose capture link points at this Spawn
    let ids = [
        CatchModule::capture_object_id(boma, false) as u32,
        CatchModule::capture_object_id(boma, true) as u32,
        WorkModule::get_int64(boma, *FIGHTER_STATUS_THROW_WORK_INT_TARGET_OBJECT) as u32,
    ];
    for id in ids {
        if id == me || !valid(id) {
            continue;
        }
        let v = sv_battle_object::module_accessor(id);
        if !in_catched(v) || LinkModule::get_parent_object_id(v, *LINK_NO_CAPTURE) as u32 != me {
            continue;
        }
        // in step with Spawn (frame f of the victim clip = his special_s frame f; frame 0 during the lunge), never
        // reaching the end (= no break free)
        let end = MotionModule::end_frame(v);
        let f = if hit { MotionModule::frame(boma) } else { 0.0 };
        MotionModule::set_rate(v, 0.0);
        MotionModule::set_frame(v, f.min(end - 4.0).max(0.0), false);
        break;
    }
}

pub fn install_agent(agent: &mut Agent) {
    agent.on_line(Main, drive_victim);
}
