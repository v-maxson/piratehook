use core::ffi::{c_char, c_void};

use ph_abi::*;

use crate::{config, events, hook, log as logmod, memory, scan, version};

unsafe fn cstr<'a>(p: *const c_char) -> Option<&'a str> {
        if p.is_null() {
                return None;
        }
        core::ffi::CStr::from_ptr(p).to_str().ok()
}

/// Copy `src` into caller buffer; returns Ok or OutOfRange. Always NUL-terminates.
unsafe fn copy_out(src: &str, out: *mut c_char, cap: usize) -> PhStatus {
        if out.is_null() || cap == 0 {
                return PhStatus::NullArg;
        }
        let bytes = src.as_bytes();
        if bytes.len() + 1 > cap {
                return PhStatus::OutOfRange;
        }
        core::ptr::copy_nonoverlapping(bytes.as_ptr(), out as *mut u8, bytes.len());
        *out.add(bytes.len()) = 0;
        PhStatus::Ok
}

#[unsafe(no_mangle)]
pub extern "C" fn ph_abi_version() -> u32 {
        ph_abi::ph_abi_version()
}

#[unsafe(no_mangle)]
pub extern "C" fn ph_log(level: PhLogLevel, msg: *const c_char) {
        if let Some(s) = unsafe { cstr(msg) } {
                logmod::write(level, s);
        }
}

#[unsafe(no_mangle)]
pub extern "C" fn ph_config_load(path: *const c_char) -> PhConfigHandle {
        match unsafe { cstr(path) } {
                Some(p) => config::load(p),
                None => 0,
        }
}

#[unsafe(no_mangle)]
pub extern "C" fn ph_config_free(handle: PhConfigHandle) {
        config::free(handle);
}

#[unsafe(no_mangle)]
pub extern "C" fn ph_config_get_string(
        handle: PhConfigHandle,
        key: *const c_char,
        out: *mut c_char,
        cap: usize,
) -> PhStatus {
        let Some(k) = (unsafe { cstr(key) }) else {
                return PhStatus::NullArg;
        };
        match config::get_string(handle, k) {
                Some(v) => unsafe { copy_out(&v, out, cap) },
                None => PhStatus::NotFound,
        }
}

#[unsafe(no_mangle)]
pub extern "C" fn ph_config_get_i64(
        handle: PhConfigHandle,
        key: *const c_char,
        out: *mut i64,
) -> PhStatus {
        let Some(k) = (unsafe { cstr(key) }) else {
                return PhStatus::NullArg;
        };
        if out.is_null() {
                return PhStatus::NullArg;
        }
        match config::get_i64(handle, k) {
                Some(v) => {
                        unsafe { *out = v };
                        PhStatus::Ok
                }
                None => PhStatus::NotFound,
        }
}

#[unsafe(no_mangle)]
pub extern "C" fn ph_config_get_bool(
        handle: PhConfigHandle,
        key: *const c_char,
        out: *mut i32,
) -> PhStatus {
        let Some(k) = (unsafe { cstr(key) }) else {
                return PhStatus::NullArg;
        };
        if out.is_null() {
                return PhStatus::NullArg;
        }
        match config::get_bool(handle, k) {
                Some(v) => {
                        unsafe { *out = v as i32 };
                        PhStatus::Ok
                }
                None => PhStatus::NotFound,
        }
}

#[unsafe(no_mangle)]
pub extern "C" fn ph_module_base(name: *const c_char) -> usize {
        match unsafe { cstr(name) } {
                Some(n) => memory::module_bounds(n).0,
                None => 0,
        }
}

#[unsafe(no_mangle)]
pub extern "C" fn ph_module_size(name: *const c_char) -> usize {
        match unsafe { cstr(name) } {
                Some(n) => memory::module_bounds(n).1,
                None => 0,
        }
}

#[unsafe(no_mangle)]
pub extern "C" fn ph_mem_read(addr: usize, buf: *mut c_void, len: usize) -> PhStatus {
        unsafe { memory::read(addr, buf as *mut u8, len) }
}

#[unsafe(no_mangle)]
pub extern "C" fn ph_mem_write(addr: usize, buf: *const c_void, len: usize) -> PhStatus {
        unsafe { memory::write(addr, buf as *const u8, len) }
}

#[unsafe(no_mangle)]
pub extern "C" fn ph_mem_protect(
        addr: usize,
        len: usize,
        prot: u32,
        old_out: *mut u32,
) -> PhStatus {
        unsafe { memory::protect(addr, len, prot, old_out) }
}

#[unsafe(no_mangle)]
pub extern "C" fn ph_scan_module(
        module_name: *const c_char,
        ida_pattern: *const c_char,
        out_addr: *mut usize,
) -> PhStatus {
        let Some(m) = (unsafe { cstr(module_name) }) else {
                return PhStatus::NullArg;
        };
        let Some(p) = (unsafe { cstr(ida_pattern) }) else {
                return PhStatus::NullArg;
        };
        if out_addr.is_null() {
                return PhStatus::NullArg;
        }
        let (base, size) = memory::module_bounds(m);
        match scan::scan_module(base, size, p) {
                Ok(a) => {
                        unsafe { *out_addr = a };
                        PhStatus::Ok
                }
                Err(e) => e,
        }
}

#[unsafe(no_mangle)]
pub extern "C" fn ph_hook_create(
        target: PhFnPtr,
        detour: PhFnPtr,
        trampoline_out: *mut PhFnPtr,
) -> PhHookHandle {
        unsafe { hook::create(target, detour, trampoline_out) }
}

#[unsafe(no_mangle)]
pub extern "C" fn ph_hook_enable(handle: PhHookHandle) -> PhStatus {
        hook::enable(handle)
}

#[unsafe(no_mangle)]
pub extern "C" fn ph_hook_disable(handle: PhHookHandle) -> PhStatus {
        hook::disable(handle)
}

#[unsafe(no_mangle)]
pub extern "C" fn ph_hook_remove(handle: PhHookHandle) -> PhStatus {
        hook::remove(handle)
}

#[unsafe(no_mangle)]
pub extern "C" fn ph_event_register(name: *const c_char) -> PhEventId {
        match unsafe { cstr(name) } {
                Some(n) => events::register(n),
                None => 0,
        }
}

#[unsafe(no_mangle)]
pub extern "C" fn ph_event_subscribe(
        id: PhEventId,
        cb: PhEventCallback,
        user_data: *mut c_void,
) -> PhSubscriptionHandle {
        events::subscribe(id, cb, user_data)
}

#[unsafe(no_mangle)]
pub extern "C" fn ph_event_unsubscribe(handle: PhSubscriptionHandle) -> PhStatus {
        events::unsubscribe(handle)
}

#[unsafe(no_mangle)]
pub extern "C" fn ph_event_emit(id: PhEventId, data: *mut c_void) -> PhStatus {
        events::emit(id, data)
}

#[unsafe(no_mangle)]
pub extern "C" fn ph_game_version(out: *mut PhGameVersion) -> PhStatus {
        if out.is_null() {
                return PhStatus::NullArg;
        }
        unsafe { *out = version::game_version() };
        PhStatus::Ok
}
