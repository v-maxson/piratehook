#![allow(non_snake_case, unsafe_op_in_unsafe_fn)]

mod config;
mod events;
mod ffi;
mod hook;
mod loader;
pub mod log;
mod memory;
mod scan;
mod version;

use std::{ffi::c_void, sync::Once};

use windows_sys::{
        Win32::{
                Foundation::{HMODULE, TRUE},
                System::{
                        LibraryLoader::DisableThreadLibraryCalls,
                        SystemServices::{DLL_PROCESS_ATTACH, DLL_PROCESS_DETACH},
                        Threading::CreateThread,
                },
        },
        core::BOOL,
};

static INIT: Once = Once::new();

unsafe extern "system" fn runtime_main(_param: *mut c_void) -> u32 {
        INIT.call_once(|| {
                log::init();
                log::info("PirateHook runtime starting.");
                events::init_builtin();
                events::emit(ph_abi::PH_EVENT_RUNTIME_INIT, core::ptr::null_mut());

                match loader::load_all() {
                        Ok(n) => log::info(&format!("Loaded {n} mod(s)")),
                        Err(e) => log::error(&format!("Mod loading error: {e}")),
                }

                events::emit(ph_abi::PH_EVENT_MODS_LOADED, core::ptr::null_mut());
                log::info("PirateHook runtime ready.");
        });
        0
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllMain(hinst: HMODULE, reason: u32, reserved: *mut c_void) -> BOOL {
        if reason == DLL_PROCESS_ATTACH {
                DisableThreadLibraryCalls(hinst);
                CreateThread(
                        core::ptr::null(),
                        0,
                        Some(runtime_main),
                        core::ptr::null(),
                        0,
                        core::ptr::null_mut(),
                );
        } else if reason == DLL_PROCESS_DETACH {
                if reserved.is_null() {
                        events::emit(ph_abi::PH_EVENT_RUNTIME_SHUTDOWN, core::ptr::null_mut());
                        hook::shutdown();
                }
        }

        TRUE
}
