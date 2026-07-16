#![allow(non_camel_case_types)]

use std::ffi::{c_char, c_void};

pub const PH_ABI_VERSION_MAJOR: u32 = 1;
pub const PH_ABI_VERSION_MINOR: u32 = 0;

pub const fn ph_abi_version() -> u32 {
        (PH_ABI_VERSION_MAJOR << 16) | PH_ABI_VERSION_MINOR
}

pub type PhHookHandle = usize;
pub type PhConfigHandle = usize;
pub type PhEventId = u32;
pub type PhSubscriptionHandle = usize;

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PhStatus {
        Ok = 0,
        NullArg = -1,
        NotFound = -2,
        BadPattern = -3,
        HookFailed = -4,
        ProtectFailed = -5,
        Utf8 = -6,
        Io = -7,
        AlreadyExists = -8,
        OutOfRange = -9,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PhLogLevel {
        Trace = 0,
        Debug = 1,
        Info = 2,
        Warn = 3,
        Error = 4,
}

pub const PH_EVENT_RUNTIME_INIT: PhEventId = 1;
pub const PH_EVENT_MODS_LOADED: PhEventId = 2;
pub const PH_EVENT_RUNTIME_SHUTDOWN: PhEventId = 3;
pub const PH_EVENT_FIRST_USER_ID: PhEventId = 1000;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct PhGameVersion {
        pub major: u16,
        pub minor: u16,
        pub build: u16,
        pub revision: u16,
        /// 1 if the version block was found and parsed, else 0.
        pub valid: u32,
}

pub type PhEventCallback =
        extern "C" fn(event_id: PhEventId, data: *mut c_void, user_data: *mut c_void);

pub type PhFnPtr = *mut c_void;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhModInfo {
        /// ABI the mod was built against (compare against host PH_ABI_VERSION_MAJOR).
        pub abi_major: u32,
        pub abi_minor: u32,
        /// UTF-8, NUL-terminated, statically owned by the mod. May be null.
        pub name: *const c_char,
        pub mod_version: *const c_char,
}
