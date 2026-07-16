use core::ffi::c_void;
use std::sync::{Mutex, OnceLock};

use minhook::MinHook;
use ph_abi::{PhFnPtr, PhHookHandle, PhStatus};

// Each slot stores the hook's target address (as usize so the table is Send).
// `None` == a removed hook whose handle is now defunct.
static REG: OnceLock<Mutex<Vec<Option<usize>>>> = OnceLock::new();

fn reg() -> &'static Mutex<Vec<Option<usize>>> {
        REG.get_or_init(|| Mutex::new(Vec::new()))
}

/// Create a (disabled) hook. Writes the trampoline (original callable) to
/// *tramp_out and returns a 1-based handle, or 0 on failure.
pub unsafe fn create(target: PhFnPtr, detour: PhFnPtr, tramp_out: *mut PhFnPtr) -> PhHookHandle {
        if target.is_null() || detour.is_null() || tramp_out.is_null() {
                return 0;
        }
        // Hold the registry lock across the MinHook call (serialises hook ops).
        let mut g = reg().lock().unwrap();
        match MinHook::create_hook(target as *mut c_void, detour as *mut c_void) {
                Ok(trampoline) => {
                        *tramp_out = trampoline as PhFnPtr;
                        g.push(Some(target as usize));
                        g.len() // 1-based handle
                }
                Err(_) => 0,
        }
}

pub fn enable(handle: PhHookHandle) -> PhStatus {
        let g = reg().lock().unwrap();
        match target_of(&g, handle) {
                Some(t) => match unsafe { MinHook::enable_hook(t as *mut c_void) } {
                        Ok(()) => PhStatus::Ok,
                        Err(_) => PhStatus::HookFailed,
                },
                None => PhStatus::NotFound,
        }
}

pub fn disable(handle: PhHookHandle) -> PhStatus {
        let g = reg().lock().unwrap();
        match target_of(&g, handle) {
                Some(t) => match unsafe { MinHook::disable_hook(t as *mut c_void) } {
                        Ok(()) => PhStatus::Ok,
                        Err(_) => PhStatus::HookFailed,
                },
                None => PhStatus::NotFound,
        }
}

pub fn remove(handle: PhHookHandle) -> PhStatus {
        if handle == 0 {
                return PhStatus::NullArg;
        }
        let mut g = reg().lock().unwrap();
        let target = match g.get(handle - 1).and_then(|o| *o) {
                Some(t) => t,
                None => return PhStatus::NotFound,
        };
        // remove_hook implicitly disables and restores the original bytes.
        let status = match unsafe { MinHook::remove_hook(target as *mut c_void) } {
                Ok(()) => PhStatus::Ok,
                Err(_) => PhStatus::HookFailed,
        };
        g[handle - 1] = None; // retire the handle regardless
        status
}

/// Free MinHook's global state. Called once from DllMain on clean FreeLibrary
/// unload only (never during process termination — see lib.rs). Safe to call
/// even if no hooks were ever created.
pub fn shutdown() {
        // Drop our registry first so no defunct handles linger.
        if let Some(m) = REG.get() {
                m.lock().unwrap().clear();
        }
        MinHook::uninitialize();
}

fn target_of(table: &[Option<usize>], handle: PhHookHandle) -> Option<usize> {
        if handle == 0 {
                return None;
        }
        table.get(handle - 1).copied().flatten()
}
