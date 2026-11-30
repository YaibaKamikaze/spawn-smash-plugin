//! Spot dodge -> up air (like Terry): pressing attack during the spot dodge hops him up into his up air.
//! Two steps, one frame apart: spot dodge -> JUMP (short hop), then JUMP -> ATTACK_AIR with the up-air kind set.
use smash::{app::{lua_bind::*}, lib::lua_const::*, lua2cpp::*};
use smashline::*;

/// earliest spot-dodge motion frame the attack press is taken from (the dodge's first frames stay a dodge)
const FIRST_FRAME: f32 = 3.0;

static mut PENDING: [bool; 8] = [false; 8];

/// Roll cancel (IASA) frames: forward 28 / back 30 (vanilla Ganon 33 / 38). Was a fighter_param_motion.prc edit,
/// which changed every Ganon; now Spawn's slot only: from that frame on the roll can be acted out of.
const ROLL_F_CANCEL: f32 = 28.0;
const ROLL_B_CANCEL: f32 = 30.0;

unsafe extern "C" fn dodge_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let e = WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize;
    if e >= 8 {
        return;
    }
    let status = StatusModule::status_kind(boma);
    let roll = if status == *FIGHTER_STATUS_KIND_ESCAPE_F {
        ROLL_F_CANCEL
    } else if status == *FIGHTER_STATUS_KIND_ESCAPE_B {
        ROLL_B_CANCEL
    } else {
        -1.0
    };
    if roll > 0.0 && MotionModule::frame(boma) >= roll && !CancelModule::is_enable_cancel(boma) {
        CancelModule::enable_cancel(boma);
    }
    if PENDING[e] {
        PENDING[e] = false;
        if status == *FIGHTER_STATUS_KIND_JUMP {
            ControlModule::set_attack_air_kind(boma, *FIGHTER_COMMAND_ATTACK_AIR_KIND_HI);
            fighter.change_status(FIGHTER_STATUS_KIND_ATTACK_AIR.into(), false.into());
        }
        return;
    }
    if status == *FIGHTER_STATUS_KIND_ESCAPE
        && MotionModule::frame(boma) >= FIRST_FRAME
        && ControlModule::check_button_trigger(boma, *CONTROL_PAD_BUTTON_ATTACK)
    {
        WorkModule::on_flag(boma, *FIGHTER_STATUS_WORK_ID_FLAG_RESERVE_JUMP_MINI);
        PENDING[e] = true;
        fighter.change_status(FIGHTER_STATUS_KIND_JUMP.into(), false.into());
    }
}

pub fn install(agent: &mut Agent) {
    agent.on_line(Main, dodge_frame);
}
