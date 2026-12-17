#![allow(non_snake_case)]

mod can_switch;
mod f1cb0_data;
mod helpers;
mod init;
mod instruments;
mod physics;
mod physics_curves;
mod rts;
mod run;

use core::ffi::{c_char, c_int, c_void};
use rts::RtsApi;

pub(crate) static mut API: Option<RtsApi> = None;

#[no_mangle]
pub extern "C" fn _DLLVersion(query: c_int) -> c_int {
    match query {
        1 => 104,
        2 => 0x68,
        3 => 0x6c,
        4 => 0x4c,
        5 => 0x1e0,
        6 => 0x208,
        7 => 0x204,
        8 => 0xd0,
        9 => 0xd8,
        10 => 0xe0,
        11 => 0xa4,
        12 => 0x154,
        13 => 0x88,
        14 => 0xcc,
        15 => 0x84,
        16 => 0x184,
        17 => 0x34,
        18 => 39,
        19 => 15,
        20 => 0x2c,
        21 => 0x10,
        _ => 0,
    }
}

#[no_mangle]
pub extern "C" fn _InitRTSLibrary(module: *mut c_void, dll: *mut c_void) -> c_int {
    unsafe {
        let api = rts::resolve(module, dll);
        if api.required() {
            API = Some(api);
            return 1;
        }
    }
    0
}

#[no_mangle]
pub extern "C" fn _Switched(
    loco: *mut c_void,
    eng: *mut c_void,
    switch_id: c_int,
    prev_state: c_int,
) {
    let _ = (loco, eng, switch_id, prev_state);
}

#[no_mangle]
pub extern "C" fn _ChangeLoco(loco: *mut c_void, prev: *mut c_void, state: c_int) {
    let _ = (loco, prev, state);
}

#[no_mangle]
pub extern "C" fn _CanWorkWith(slave: *mut c_void, series: *const c_char) -> c_int {
    let _ = (slave, series);
    0
}

#[no_mangle]
pub static mut ___CPPdebugHook: *mut c_void = core::ptr::null_mut();
