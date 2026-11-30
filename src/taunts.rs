//! Taunts: no motion, only a voice line, usable almost anywhere (ground, air, during his moves),
//! but NOT while hurt (hitstun / knockback / tumble / hitlag from a hit), in freefall, grabbed, stunned, asleep,
//! buried, frozen, knocked down, or while dead / entering.
//!   up   = "Wanna die?"       side = "I'll crush you!"       down = "Fool!"
//! The lines are SC2 battle voices (root.olk 4/951 = Spawn's English pack, its second XHDp bank = phrases, clips
//! 48 / 46 / 43; tools/sc2_audio/mmx_extract.py), encoded to IDSP (tools/smash/idsp.py) into Spawn's OWN voice bank
//! sound/bank/fighter_voice/vc_ganon_c96.nus3audio (tools/smash/nus3audio.py) in the tracks of Ganon's taunt
//! voices, vc_ganon_appeal_H01 / S01 / L01, which nothing else of Spawn's plays. Vanilla Ganon keeps his bank.
//!
//! The vanilla taunt (APPEAL status + motion) must never start for Spawn. Redirecting the APPEAL status would re-read
//! the same press and loop, so the taunt COMMAND itself is removed: the APPEAL bits of command
//! category 2 are cleared for Spawn in ControlModule::get_command_flag_cat (a skyline hook, the function every status
//! reads its commands from), and the d-pad is read here as raw buttons instead.
use smash::{app::{lua_bind::*, *}, lib::lua_const::*, lua2cpp::*, phx::Hash40};
use smashline::*;

/// frames until another taunt line can start (= the length of the line playing, so lines never overlap)
static mut BUSY: [i32; 8] = [0; 8];

/// (voice label in vc_ganon_c96, frames it lasts at 60 fps)
const UP: (&str, i32) = ("vc_ganon_appeal_h01", 58);     // "Wanna die?"       46388 samples @ 48 kHz
const SIDE: (&str, i32) = ("vc_ganon_appeal_s01", 58);   // "I'll crush you!"  46080
const DOWN: (&str, i32) = ("vc_ganon_appeal_l01", 44);   // "Fool!"            34868

unsafe fn is_spawn(boma: *mut BattleObjectModuleAccessor) -> bool {
    utility::get_category(&mut *boma) == *BATTLE_OBJECT_CATEGORY_FIGHTER
        && utility::get_kind(&mut *boma) == *FIGHTER_KIND_GANON
        && crate::is_spawn_color(WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR))
}

#[skyline::hook(replace = ControlModule::get_command_flag_cat)]
unsafe fn get_command_flag_cat_hook(boma: &mut BattleObjectModuleAccessor, category: i32) -> i32 {
    let flags = original!()(boma, category);
    if category == 1 && is_spawn(boma) {
        return flags & !(*FIGHTER_PAD_CMD_CAT2_FLAG_APPEAL_HI | *FIGHTER_PAD_CMD_CAT2_FLAG_APPEAL_LW
            | *FIGHTER_PAD_CMD_CAT2_FLAG_APPEAL_S_L | *FIGHTER_PAD_CMD_CAT2_FLAG_APPEAL_S_R
            | *FIGHTER_PAD_CMD_CAT2_FLAG_APPEAL_SMASH);
    }
    flags
}

/// statuses he can't taunt in (on top of the generic checks in `can_taunt`)
unsafe fn blocked_status(s: i32) -> bool {
    [
        // knockback / hitstun / tumble and its bounces / techs
        *FIGHTER_STATUS_KIND_DAMAGE, *FIGHTER_STATUS_KIND_DAMAGE_AIR, *FIGHTER_STATUS_KIND_DAMAGE_FLY,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_ROLL, *FIGHTER_STATUS_KIND_DAMAGE_FLY_METEOR,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_LR, *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_U,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_D, *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_JUMP_BOARD,
        *FIGHTER_STATUS_KIND_DAMAGE_FALL, *FIGHTER_STATUS_KIND_STOP_CEIL, *FIGHTER_STATUS_KIND_STOP_WALL,
        *FIGHTER_STATUS_KIND_PASSIVE, *FIGHTER_STATUS_KIND_PASSIVE_FB, *FIGHTER_STATUS_KIND_PASSIVE_CEIL,
        *FIGHTER_STATUS_KIND_PASSIVE_WALL, *FIGHTER_STATUS_KIND_PASSIVE_WALL_JUMP,
        *FIGHTER_STATUS_KIND_SAVING_DAMAGE, *FIGHTER_STATUS_KIND_SAVING_DAMAGE_AIR,
        *FIGHTER_STATUS_KIND_SAVING_DAMAGE_FLY, *FIGHTER_STATUS_KIND_LANDING_DAMAGE_LIGHT,
        *FIGHTER_STATUS_KIND_TREAD_DAMAGE, *FIGHTER_STATUS_KIND_TREAD_DAMAGE_AIR, *FIGHTER_STATUS_KIND_TREAD_DAMAGE_RV,
        *FIGHTER_STATUS_KIND_TREAD_FALL, *FIGHTER_STATUS_KIND_SLIP_DAMAGE, *FIGHTER_STATUS_KIND_MISS_FOOT,
        // freefall
        *FIGHTER_STATUS_KIND_FALL_SPECIAL, *FIGHTER_STATUS_KIND_LANDING_FALL_SPECIAL,
        // knocked down
        *FIGHTER_STATUS_KIND_DOWN, *FIGHTER_STATUS_KIND_DOWN_WAIT, *FIGHTER_STATUS_KIND_DOWN_WAIT_CONTINUE,
        *FIGHTER_STATUS_KIND_DOWN_CONTINUE, *FIGHTER_STATUS_KIND_DOWN_DAMAGE, *FIGHTER_STATUS_KIND_DOWN_REFLECT_LR,
        *FIGHTER_STATUS_KIND_DOWN_SPOT, *FIGHTER_STATUS_KIND_DOWN_EAT, *FIGHTER_STATUS_KIND_LAY_DOWN,
        // stunned / asleep / buried / frozen
        *FIGHTER_STATUS_KIND_FURAFURA, *FIGHTER_STATUS_KIND_FURAFURA_STAND, *FIGHTER_STATUS_KIND_FURAFURA_END,
        *FIGHTER_STATUS_KIND_SHIELD_BREAK_FLY, *FIGHTER_STATUS_KIND_SHIELD_BREAK_FALL,
        *FIGHTER_STATUS_KIND_SHIELD_BREAK_DOWN,
        *FIGHTER_STATUS_KIND_DAMAGE_SLEEP_START, *FIGHTER_STATUS_KIND_DAMAGE_SLEEP,
        *FIGHTER_STATUS_KIND_DAMAGE_SLEEP_FALL, *FIGHTER_STATUS_KIND_DAMAGE_SLEEP_END,
        *FIGHTER_STATUS_KIND_DAMAGE_SONG_START, *FIGHTER_STATUS_KIND_DAMAGE_SONG, *FIGHTER_STATUS_KIND_DAMAGE_SONG_FALL,
        *FIGHTER_STATUS_KIND_DAMAGE_SONG_END, *FIGHTER_STATUS_KIND_BURY, *FIGHTER_STATUS_KIND_BURY_WAIT,
        *FIGHTER_STATUS_KIND_BURY_JUMP, *FIGHTER_STATUS_KIND_ICE, *FIGHTER_STATUS_KIND_ICE_JUMP,
        *FIGHTER_STATUS_KIND_BIND,
        // grabbed / thrown / swallowed (CaptureModule covers the rest)
        *FIGHTER_STATUS_KIND_CAPTURE_PULLED, *FIGHTER_STATUS_KIND_CAPTURE_WAIT, *FIGHTER_STATUS_KIND_CAPTURE_DAMAGE,
        *FIGHTER_STATUS_KIND_CAPTURE_CUT, *FIGHTER_STATUS_KIND_CAPTURE_JUMP, *FIGHTER_STATUS_KIND_THROWN,
        *FIGHTER_STATUS_KIND_SWALLOWED, *FIGHTER_STATUS_KIND_SWALLOWED_CAPTURE, *FIGHTER_STATUS_KIND_SWALLOWED_THROWN,
        *FIGHTER_STATUS_KIND_SWALLOWED_THROWN_STAR, *FIGHTER_STATUS_KIND_SWALLOWED_DRINK,
        *FIGHTER_STATUS_KIND_SWALLOWED_CANCEL, *FIGHTER_STATUS_KIND_SWALLOWED_CANCELED,
        *FIGHTER_STATUS_KIND_CATCHED_GANON, *FIGHTER_STATUS_KIND_CATCHED_AIR_GANON,
        *FIGHTER_STATUS_KIND_CATCHED_AIR_FALL_GANON, *FIGHTER_STATUS_KIND_CATCHED_AIR_END_GANON,
        *FIGHTER_STATUS_KIND_CATCHED_CUT_GANON, *FIGHTER_STATUS_KIND_CATCHED_RIDLEY,
        *FIGHTER_STATUS_KIND_CATCHED_REFLET, *FIGHTER_STATUS_KIND_CLUNG_GANON, *FIGHTER_STATUS_KIND_CLUNG_DIDDY,
        *FIGHTER_STATUS_KIND_CLUNG_CAPTAIN, *FIGHTER_STATUS_KIND_SHOULDERED_DONKEY_START,
        *FIGHTER_STATUS_KIND_SHOULDERED_DONKEY, *FIGHTER_STATUS_KIND_SHOULDERED_DONKEY_THROWN,
        *FIGHTER_STATUS_KIND_KOOPA_DIVED, *FIGHTER_STATUS_KIND_YOSHI_EGG, *FIGHTER_STATUS_KIND_MEWTWO_THROWN,
        *FIGHTER_STATUS_KIND_BITTEN_WARIO_START, *FIGHTER_STATUS_KIND_BITTEN_WARIO,
        *FIGHTER_STATUS_KIND_BITTEN_WARIO_END,
        // not in play
        *FIGHTER_STATUS_KIND_DEAD, *FIGHTER_STATUS_KIND_REBIRTH, *FIGHTER_STATUS_KIND_ENTRY,
        *FIGHTER_STATUS_KIND_STANDBY, *FIGHTER_STATUS_KIND_WIN, *FIGHTER_STATUS_KIND_LOSE,
    ]
    .contains(&s)
}

unsafe fn can_taunt(boma: *mut BattleObjectModuleAccessor) -> bool {
    !blocked_status(StatusModule::status_kind(boma))
        && WorkModule::get_float(boma, *FIGHTER_INSTANCE_WORK_ID_FLOAT_DAMAGE_REACTION_FRAME) <= 0.0  // hitstun
        && !StopModule::is_damage(boma)          // hitlag of being hit
        && !CaptureModule::is_capture(boma)      // held by anyone / any final smash
}

unsafe extern "C" fn taunt_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let e = WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize;
    if e >= 8 {
        return;
    }
    if BUSY[e] > 0 {
        BUSY[e] -= 1;
        return;
    }
    let line = if ControlModule::check_button_trigger(boma, *CONTROL_PAD_BUTTON_APPEAL_HI) {
        UP
    } else if ControlModule::check_button_trigger(boma, *CONTROL_PAD_BUTTON_APPEAL_S_L)
        || ControlModule::check_button_trigger(boma, *CONTROL_PAD_BUTTON_APPEAL_S_R)
    {
        SIDE
    } else if ControlModule::check_button_trigger(boma, *CONTROL_PAD_BUTTON_APPEAL_LW) {
        DOWN
    } else {
        return;
    };
    if !can_taunt(boma) {
        return;
    }
    SoundModule::play_se(boma, Hash40::new(line.0), true, false, false, false, enSEType(0));
    BUSY[e] = line.1;
}

pub fn install(agent: &mut Agent) {
    skyline::install_hooks!(get_command_flag_cat_hook);
    agent.on_line(Main, taunt_frame);
}
