//! Press-again strings: jab 1 -> 2 -> 3 (Night Stalker Flurry) and F-tilt 1 -> 2 (Dread Lancer).
//!
//! Ganon's common jab status never chained (Ganon has no combo, and it only counts presses made after the combo
//! opens), so the chain is done here: an attack press is remembered for BUFFER frames, and once the current hit
//! reaches its link frame the next motion starts. The link frames are where the next SC2 motion starts from:
//!   jab 2 (6A,B) starts from the stance -> link from jab 1 frame 16 (after its hit), 4-frame blend
//!   jab 3 (6A,B,B) starts from jab 2's frame-20 pose -> link at jab 2 frame 20, 3-frame blend
//!   ftilt 2 (6B,B) starts from the stance -> link from 6B frame 26, 6-frame blend (what the old single motion used)
//! Presses in a motion's first frames are ignored (that is the press that started it).
use smash::{app::{lua_bind::*}, hash40, lib::lua_const::*, lua2cpp::*, phx::*};
use smashline::*;

const BUFFER: i32 = 12;

struct Link {
    from: &'static str,
    to: &'static str,
    open: f32,
    close: f32,
    blend: f32,
}

const LINKS: &[Link] = &[
    Link { from: "attack_11", to: "attack_12", open: 13.0, close: 44.0, blend: 4.0 },   // jab 1 = SC2 A, hit 10-12
    Link { from: "attack_12", to: "attack_13", open: 22.0, close: 40.0, blend: 3.0 },   // after jab 2's hit 19-21
    Link { from: "attack_s3_s", to: "attack_s3_s2", open: 26.0, close: 40.0, blend: 6.0 },
];

static mut BUF: [i32; 8] = [0; 8];
static mut LAST_MOT: [u64; 8] = [0; 8];

unsafe extern "C" fn strings_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let e = WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize;
    if e >= 8 {
        return;
    }
    let status = StatusModule::status_kind(boma);
    if status != *FIGHTER_STATUS_KIND_ATTACK && status != *FIGHTER_STATUS_KIND_ATTACK_S3 {
        BUF[e] = 0;
        return;
    }
    let mot = MotionModule::motion_kind(boma);
    if mot != LAST_MOT[e] {
        LAST_MOT[e] = mot;
        BUF[e] = 0;
    }
    let f = MotionModule::frame(boma);
    if f > 3.0 && ControlModule::check_button_trigger(boma, *CONTROL_PAD_BUTTON_ATTACK) {
        BUF[e] = BUFFER;
    } else if BUF[e] > 0 {
        BUF[e] -= 1;
    }
    if BUF[e] == 0 {
        return;
    }
    for l in LINKS {
        if mot == hash40(l.from) && f >= l.open && f < l.close && !StopModule::is_stop(boma) {
            // the previous hit's script never reaches its own clear when the next hit starts early (fast presses):
            // its hitboxes would stay out and keep the "already hit" record, so the next hit couldn't connect
            AttackModule::clear_all(boma);
            AttackModule::clear_inflict_kind_status(boma);
            MotionModule::change_motion(boma, Hash40::new(l.to), 0.0, 1.0, false, l.blend, false, false);
            BUF[e] = 0;
            LAST_MOT[e] = hash40(l.to);
            break;
        }
    }
}

pub fn install(agent: &mut Agent) {
    agent.on_line(Main, strings_frame);
}
