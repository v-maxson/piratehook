use core::ffi::{c_char, c_void};
use std::ffi::CString;

pub use ph_abi::{
        PH_ABI_VERSION_MAJOR, PH_ABI_VERSION_MINOR, PH_EVENT_MODS_LOADED, PH_EVENT_RUNTIME_INIT,
        PH_EVENT_RUNTIME_SHUTDOWN, PhEventCallback, PhEventId, PhGameVersion, PhLogLevel,
        PhModInfo, PhStatus,
};
use ph_abi::{PhFnPtr, PhHookHandle, PhSubscriptionHandle};

#[link(name = "piratehook.dll")]
unsafe extern "C" {
        fn ph_abi_version() -> u32;
        fn ph_log(level: PhLogLevel, msg: *const c_char);
        fn ph_module_base(name: *const c_char) -> usize;
        fn ph_module_size(name: *const c_char) -> usize;
        fn ph_scan_module(m: *const c_char, p: *const c_char, out: *mut usize) -> PhStatus;
        fn ph_hook_create(t: PhFnPtr, d: PhFnPtr, tramp: *mut PhFnPtr) -> PhHookHandle;
        fn ph_hook_enable(h: PhHookHandle) -> PhStatus;
        fn ph_hook_disable(h: PhHookHandle) -> PhStatus;
        fn ph_event_subscribe(
                id: PhEventId,
                cb: PhEventCallback,
                ud: *mut c_void,
        ) -> PhSubscriptionHandle;
        fn ph_game_version(out: *mut PhGameVersion) -> PhStatus;
}

pub fn host_abi_version() -> u32 {
        unsafe { ph_abi_version() }
}

pub fn log(level: PhLogLevel, msg: &str) {
        if let Ok(c) = CString::new(msg) {
                unsafe { ph_log(level, c.as_ptr()) };
        }
}

pub fn info(msg: &str) {
        log(PhLogLevel::Info, msg);
}

pub fn module_bounds(name: &str) -> (usize, usize) {
        let c = CString::new(name).unwrap_or_default();
        unsafe { (ph_module_base(c.as_ptr()), ph_module_size(c.as_ptr())) }
}

pub fn scan(module: &str, ida_pattern: &str) -> Option<usize> {
        let m = CString::new(module).ok()?;
        let p = CString::new(ida_pattern).ok()?;
        let mut out = 0usize;
        match unsafe { ph_scan_module(m.as_ptr(), p.as_ptr(), &mut out) } {
                PhStatus::Ok => Some(out),
                _ => None,
        }
}

/// Safe-ish hook wrapper. `target`/`detour` are raw code addresses; the returned
/// trampoline calls the original. Still `unsafe` in spirit — you are patching code.
pub struct Hook {
        handle: PhHookHandle,
        pub trampoline: PhFnPtr,
}

impl Hook {
        pub fn new(target: usize, detour: usize) -> Option<Hook> {
                let mut tramp: PhFnPtr = core::ptr::null_mut();
                let h = unsafe { ph_hook_create(target as PhFnPtr, detour as PhFnPtr, &mut tramp) };
                if h == 0 {
                        None
                } else {
                        Some(Hook {
                                handle: h,
                                trampoline: tramp,
                        })
                }
        }
        pub fn enable(&self) -> PhStatus {
                unsafe { ph_hook_enable(self.handle) }
        }
        pub fn disable(&self) -> PhStatus {
                unsafe { ph_hook_disable(self.handle) }
        }
}

pub fn subscribe(id: PhEventId, cb: PhEventCallback, user: *mut c_void) -> PhSubscriptionHandle {
        unsafe { ph_event_subscribe(id, cb, user) }
}

pub fn game_version() -> PhGameVersion {
        let mut v = PhGameVersion::default();
        unsafe { ph_game_version(&mut v) };
        v
}

/// Macro to emit the required mod entry contract with correct ABI stamping.
#[macro_export]
macro_rules! ph_declare_mod {
        (name: $name:literal, version: $ver:literal, load: $load:expr) => {
                #[no_mangle]
                pub extern "C" fn ph_mod_query(info: *mut $crate::PhModInfo) -> i32 {
                        if info.is_null() {
                                return -1;
                        }
                        unsafe {
                                (*info).abi_major = $crate::PH_ABI_VERSION_MAJOR;
                                (*info).abi_minor = $crate::PH_ABI_VERSION_MINOR;
                                (*info).name =
                                        concat!($name, "\0").as_ptr() as *const core::ffi::c_char;
                                (*info).mod_version =
                                        concat!($ver, "\0").as_ptr() as *const core::ffi::c_char;
                        }
                        0
                }
                #[no_mangle]
                pub extern "C" fn ph_mod_load() -> i32 {
                        let f: fn() -> i32 = $load;
                        f()
                }
        };
}
