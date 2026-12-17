#![allow(non_snake_case)]

use core::ffi::c_void;

pub type Rt = *mut c_void;

#[repr(C)]
pub struct RtsApi {
    pub dll: Rt,
    pub GetInteger: Option<extern "C" fn(loco: Rt, code: i32, index: i32) -> i32>,
    pub SetIntegerG: Option<extern "C" fn(loco: Rt, code: i32, value: i32) -> i32>,
    pub GetNamedInteger: Option<extern "C" fn(a: Rt, b: Rt, c: i32, d: i32) -> i32>,
    pub IsSMSTriggerOn: Option<extern "C" fn(a: Rt, b: Rt, c: i32) -> i32>,
    pub GetTrackItems: Option<extern "C" fn(a: Rt) -> *mut c_void>,
    pub GetObject: Option<
        extern "C" fn(dll: Rt, obj: Rt, code: i32, index: i32, sub: i32) -> *mut c_void,
    >,
    pub GetObjectByName: Option<
        extern "C" fn(dll: Rt, obj: Rt, code: i32, name: *const u16, sub: i32) -> *mut c_void,
    >,
    pub GetLocoObject: Option<
        extern "C" fn(dll: Rt, loco: Rt, code: i32, index: i32, sub: i32) -> *mut c_void,
    >,
    pub GetLocoObjectByName: Option<
        extern "C" fn(dll: Rt, loco: Rt, code: i32, name: *const u16, sub: i32) -> *mut c_void,
    >,
    pub GetCabObject: Option<
        extern "C" fn(dll: Rt, cab: Rt, code: i32, index: i32, sub: i32) -> *mut c_void,
    >,
    pub GetCabObjectByName: Option<
        extern "C" fn(dll: Rt, cab: Rt, code: i32, name: *const u16, sub: i32) -> *mut c_void,
    >,
}

impl RtsApi {
    pub fn required(&self) -> bool {
        self.GetInteger.is_some()
            && self.SetIntegerG.is_some()
            && self.GetObject.is_some()
            && self.GetObjectByName.is_some()
            && self.GetLocoObject.is_some()
            && self.GetLocoObjectByName.is_some()
            && self.GetCabObject.is_some()
            && self.GetCabObjectByName.is_some()
    }
}

#[inline]
fn name_ptr(m: Rt, name: &[u8]) -> *const c_void {
    unsafe { GetProcAddress(m, name.as_ptr() as *const i8) }
}

#[link(name = "kernel32")]
extern "system" {
    fn GetProcAddress(module: *mut c_void, name: *const i8) -> *mut c_void;
}

pub unsafe fn resolve(module: Rt, dll: Rt) -> RtsApi {
    RtsApi {
        dll,
        GetInteger: core::mem::transmute(name_ptr(module, b"_RTSGetInteger\0")),
        SetIntegerG: core::mem::transmute(name_ptr(module, b"_RTSSetIntegerG\0")),
        GetNamedInteger: core::mem::transmute(name_ptr(module, b"_RTSGetNamedInteger\0")),
        IsSMSTriggerOn: core::mem::transmute(name_ptr(module, b"_RTSIsSMSTriggerOn\0")),
        GetTrackItems: core::mem::transmute(name_ptr(module, b"_RTSGetTrackItems\0")),
        GetObject: core::mem::transmute(name_ptr(module, b"_RTSGetObject\0")),
        GetObjectByName: core::mem::transmute(name_ptr(module, b"_RTSGetObjectByName\0")),
        GetLocoObject: core::mem::transmute(name_ptr(module, b"_RTSGetLocoObject\0")),
        GetLocoObjectByName: core::mem::transmute(name_ptr(module, b"_RTSGetLocoObjectByName\0")),
        GetCabObject: core::mem::transmute(name_ptr(module, b"_RTSGetCabObject\0")),
        GetCabObjectByName: core::mem::transmute(name_ptr(module, b"_RTSGetCabObjectByName\0")),
    }
}
