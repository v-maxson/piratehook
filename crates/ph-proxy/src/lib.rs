#![allow(non_snake_case, unsafe_op_in_unsafe_fn)]

use core::ffi::c_void;
use core::mem::transmute;
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::sync::OnceLock;

use windows_sys::Win32::Foundation::{HANDLE, HMODULE, TRUE};
use windows_sys::Win32::System::LibraryLoader::{
        DisableThreadLibraryCalls, GetProcAddress, LoadLibraryW,
};
use windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW;
use windows_sys::Win32::System::SystemServices::DLL_PROCESS_ATTACH;
use windows_sys::Win32::System::Threading::CreateThread;
use windows_sys::Win32::UI::WindowsAndMessaging::{
        MB_ICONWARNING, MB_OK, MB_SETFOREGROUND, MB_TOPMOST, MessageBoxW,
};
use windows_sys::core::{BOOL, PCSTR, PCWSTR, PSTR, PWSTR};

// --- Function Pointers ---
type FnGfviA = unsafe extern "system" fn(PCSTR, u32, u32, *mut c_void) -> BOOL;
type FnGfviW = unsafe extern "system" fn(PCWSTR, u32, u32, *mut c_void) -> BOOL;
type FnGfviExA = unsafe extern "system" fn(u32, PCSTR, u32, u32, *mut c_void) -> BOOL;
type FnGfviExW = unsafe extern "system" fn(u32, PCWSTR, u32, u32, *mut c_void) -> BOOL;
type FnGfviByHandle = unsafe extern "system" fn(u32, HANDLE, *mut *mut c_void, *mut u32) -> BOOL;
type FnGfviSizeA = unsafe extern "system" fn(PCSTR, *mut u32) -> u32;
type FnGfviSizeW = unsafe extern "system" fn(PCWSTR, *mut u32) -> u32;
type FnGfviSizeExA = unsafe extern "system" fn(u32, PCSTR, *mut u32) -> u32;
type FnGfviSizeExW = unsafe extern "system" fn(u32, PCWSTR, *mut u32) -> u32;
type FnVerFindFileA =
        unsafe extern "system" fn(u32, PCSTR, PCSTR, PCSTR, PSTR, *mut u32, PSTR, *mut u32) -> u32;
type FnVerFindFileW = unsafe extern "system" fn(
        u32,
        PCWSTR,
        PCWSTR,
        PCWSTR,
        PWSTR,
        *mut u32,
        PWSTR,
        *mut u32,
) -> u32;
type FnVerInstallFileA =
        unsafe extern "system" fn(u32, PCSTR, PCSTR, PCSTR, PCSTR, PCSTR, PSTR, *mut u32) -> u32;
type FnVerInstallFileW = unsafe extern "system" fn(
        u32,
        PCWSTR,
        PCWSTR,
        PCWSTR,
        PCWSTR,
        PCWSTR,
        PWSTR,
        *mut u32,
) -> u32;
type FnVerLanguageNameA = unsafe extern "system" fn(u32, PSTR, u32) -> u32;
type FnVerLanguageNameW = unsafe extern "system" fn(u32, PWSTR, u32) -> u32;
type FnVerQueryValueA =
        unsafe extern "system" fn(*const c_void, PCSTR, *mut *mut c_void, *mut u32) -> BOOL;
type FnVerQueryValueW =
        unsafe extern "system" fn(*const c_void, PCWSTR, *mut *mut c_void, *mut u32) -> BOOL;

// --- Exports ---

struct RealExports {
        gfvi_a: FnGfviA,
        gfvi_w: FnGfviW,
        gfvi_ex_a: FnGfviExA,
        gfvi_ex_w: FnGfviExW,
        gfvi_by_handle: FnGfviByHandle,
        gfvi_size_a: FnGfviSizeA,
        gfvi_size_w: FnGfviSizeW,
        gfvi_size_ex_a: FnGfviSizeExA,
        gfvi_size_ex_w: FnGfviSizeExW,
        ver_find_file_a: FnVerFindFileA,
        ver_find_file_w: FnVerFindFileW,
        ver_install_file_a: FnVerInstallFileA,
        ver_install_file_w: FnVerInstallFileW,
        ver_language_name_a: FnVerLanguageNameA,
        ver_language_name_w: FnVerLanguageNameW,
        ver_query_value_a: FnVerQueryValueA,
        ver_query_value_w: FnVerQueryValueW,
}

static REAL: OnceLock<Option<RealExports>> = OnceLock::new();

fn real() -> Option<&'static RealExports> {
        REAL.get_or_init(|| unsafe { load_real() }).as_ref()
}

unsafe fn load_real() -> Option<RealExports> {
        let mut dir = [0u16; 260];
        let n = GetSystemDirectoryW(dir.as_mut_ptr(), dir.len() as u32);

        if n == 0 || n as usize >= dir.len() {
                return None;
        }

        let mut path: Vec<u16> = dir[..n as usize].to_vec();
        path.push(b'\\' as u16);
        path.extend("version.dll".encode_utf16());
        path.push(0);
        let h: HMODULE = LoadLibraryW(path.as_ptr());
        if h.is_null() {
                return None;
        }

        macro_rules! sym {
                ($name:literal) => {
                        match GetProcAddress(h, concat!($name, "\0").as_ptr()) {
                                Some(f) => transmute(f),
                                None => return None,
                        }
                };
        }

        Some(RealExports {
                gfvi_a: sym!("GetFileVersionInfoA"),
                gfvi_w: sym!("GetFileVersionInfoW"),
                gfvi_ex_a: sym!("GetFileVersionInfoExA"),
                gfvi_ex_w: sym!("GetFileVersionInfoExW"),
                gfvi_by_handle: sym!("GetFileVersionInfoByHandle"),
                gfvi_size_a: sym!("GetFileVersionInfoSizeA"),
                gfvi_size_w: sym!("GetFileVersionInfoSizeW"),
                gfvi_size_ex_a: sym!("GetFileVersionInfoSizeExA"),
                gfvi_size_ex_w: sym!("GetFileVersionInfoSizeExW"),
                ver_find_file_a: sym!("VerFindFileA"),
                ver_find_file_w: sym!("VerFindFileW"),
                ver_install_file_a: sym!("VerInstallFileA"),
                ver_install_file_w: sym!("VerInstallFileW"),
                ver_language_name_a: sym!("VerLanguageNameA"),
                ver_language_name_w: sym!("VerLanguageNameW"),
                ver_query_value_a: sym!("VerQueryValueA"),
                ver_query_value_w: sym!("VerQueryValueW"),
        })
}

// --- Thunks ---

#[unsafe(no_mangle)]
pub extern "system" fn GetFileVersionInfoA(
        name: PCSTR,
        handle: u32,
        len: u32,
        data: *mut c_void,
) -> BOOL {
        match real() {
                Some(r) => unsafe { (r.gfvi_a)(name, handle, len, data) },
                None => 0,
        }
}

#[unsafe(no_mangle)]
pub extern "system" fn GetFileVersionInfoW(
        name: PCWSTR,
        handle: u32,
        len: u32,
        data: *mut c_void,
) -> BOOL {
        match real() {
                Some(r) => unsafe { (r.gfvi_w)(name, handle, len, data) },
                None => 0,
        }
}

#[unsafe(no_mangle)]
pub extern "system" fn GetFileVersionInfoExA(
        flags: u32,
        name: PCSTR,
        handle: u32,
        len: u32,
        data: *mut c_void,
) -> BOOL {
        match real() {
                Some(r) => unsafe { (r.gfvi_ex_a)(flags, name, handle, len, data) },
                None => 0,
        }
}

#[unsafe(no_mangle)]
pub extern "system" fn GetFileVersionInfoExW(
        flags: u32,
        name: PCWSTR,
        handle: u32,
        len: u32,
        data: *mut c_void,
) -> BOOL {
        match real() {
                Some(r) => unsafe { (r.gfvi_ex_w)(flags, name, handle, len, data) },
                None => 0,
        }
}

#[unsafe(no_mangle)]
pub extern "system" fn GetFileVersionInfoByHandle(
        flags: u32,
        file: HANDLE,
        data_out: *mut *mut c_void,
        len_out: *mut u32,
) -> BOOL {
        match real() {
                Some(r) => unsafe { (r.gfvi_by_handle)(flags, file, data_out, len_out) },
                None => 0,
        }
}

#[unsafe(no_mangle)]
pub extern "system" fn GetFileVersionInfoSizeA(name: PCSTR, handle: *mut u32) -> u32 {
        match real() {
                Some(r) => unsafe { (r.gfvi_size_a)(name, handle) },
                None => 0,
        }
}

#[unsafe(no_mangle)]
pub extern "system" fn GetFileVersionInfoSizeW(name: PCWSTR, handle: *mut u32) -> u32 {
        match real() {
                Some(r) => unsafe { (r.gfvi_size_w)(name, handle) },
                None => 0,
        }
}

#[unsafe(no_mangle)]
pub extern "system" fn GetFileVersionInfoSizeExA(flags: u32, name: PCSTR, handle: *mut u32) -> u32 {
        match real() {
                Some(r) => unsafe { (r.gfvi_size_ex_a)(flags, name, handle) },
                None => 0,
        }
}

#[unsafe(no_mangle)]
pub extern "system" fn GetFileVersionInfoSizeExW(
        flags: u32,
        name: PCWSTR,
        handle: *mut u32,
) -> u32 {
        match real() {
                Some(r) => unsafe { (r.gfvi_size_ex_w)(flags, name, handle) },
                None => 0,
        }
}

#[unsafe(no_mangle)]
pub extern "system" fn VerFindFileA(
        flags: u32,
        file: PCSTR,
        windir: PCSTR,
        appdir: PCSTR,
        curdir: PSTR,
        curdir_len: *mut u32,
        destdir: PSTR,
        destdir_len: *mut u32,
) -> u32 {
        match real() {
                Some(r) => unsafe {
                        (r.ver_find_file_a)(
                                flags,
                                file,
                                windir,
                                appdir,
                                curdir,
                                curdir_len,
                                destdir,
                                destdir_len,
                        )
                },
                None => 0,
        }
}

#[unsafe(no_mangle)]
pub extern "system" fn VerFindFileW(
        flags: u32,
        file: PCWSTR,
        windir: PCWSTR,
        appdir: PCWSTR,
        curdir: PWSTR,
        curdir_len: *mut u32,
        destdir: PWSTR,
        destdir_len: *mut u32,
) -> u32 {
        match real() {
                Some(r) => unsafe {
                        (r.ver_find_file_w)(
                                flags,
                                file,
                                windir,
                                appdir,
                                curdir,
                                curdir_len,
                                destdir,
                                destdir_len,
                        )
                },
                None => 0,
        }
}

#[unsafe(no_mangle)]
pub extern "system" fn VerInstallFileA(
        flags: u32,
        src: PCSTR,
        dest: PCSTR,
        srcdir: PCSTR,
        destdir: PCSTR,
        curdir: PCSTR,
        tmpfile: PSTR,
        tmpfile_len: *mut u32,
) -> u32 {
        match real() {
                Some(r) => unsafe {
                        (r.ver_install_file_a)(
                                flags,
                                src,
                                dest,
                                srcdir,
                                destdir,
                                curdir,
                                tmpfile,
                                tmpfile_len,
                        )
                },
                None => 0,
        }
}

#[unsafe(no_mangle)]
pub extern "system" fn VerInstallFileW(
        flags: u32,
        src: PCWSTR,
        dest: PCWSTR,
        srcdir: PCWSTR,
        destdir: PCWSTR,
        curdir: PCWSTR,
        tmpfile: PWSTR,
        tmpfile_len: *mut u32,
) -> u32 {
        match real() {
                Some(r) => unsafe {
                        (r.ver_install_file_w)(
                                flags,
                                src,
                                dest,
                                srcdir,
                                destdir,
                                curdir,
                                tmpfile,
                                tmpfile_len,
                        )
                },
                None => 0,
        }
}

#[unsafe(no_mangle)]
pub extern "system" fn VerLanguageNameA(lang: u32, buf: PSTR, size: u32) -> u32 {
        match real() {
                Some(r) => unsafe { (r.ver_language_name_a)(lang, buf, size) },
                None => 0,
        }
}

#[unsafe(no_mangle)]
pub extern "system" fn VerLanguageNameW(lang: u32, buf: PWSTR, size: u32) -> u32 {
        match real() {
                Some(r) => unsafe { (r.ver_language_name_w)(lang, buf, size) },
                None => 0,
        }
}

#[unsafe(no_mangle)]
pub extern "system" fn VerQueryValueA(
        block: *const c_void,
        sub: PCSTR,
        out: *mut *mut c_void,
        len: *mut u32,
) -> BOOL {
        match real() {
                Some(r) => unsafe { (r.ver_query_value_a)(block, sub, out, len) },
                None => 0,
        }
}

#[unsafe(no_mangle)]
pub extern "system" fn VerQueryValueW(
        block: *const c_void,
        sub: PCWSTR,
        out: *mut *mut c_void,
        len: *mut u32,
) -> BOOL {
        match real() {
                Some(r) => unsafe { (r.ver_query_value_w)(block, sub, out, len) },
                None => 0,
        }
}

// --- Bootstrap ---

// L"piratehook.dll" as a NUL-terminated UTF-16 literal.
const RUNTIME_DLL: &[u16] = &[
        b'p' as u16,
        b'i' as u16,
        b'r' as u16,
        b'a' as u16,
        b't' as u16,
        b'e' as u16,
        b'h' as u16,
        b'o' as u16,
        b'o' as u16,
        b'k' as u16,
        b'.' as u16,
        b'd' as u16,
        b'l' as u16,
        b'l' as u16,
        0,
];

// Builds a NUL-terminated UTF-16 string suitable for Win32 PCWSTR params.
fn wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

unsafe extern "system" fn bootstrap(_param: *mut c_void) -> u32 {
        // Shown here (on the background thread), not in DllMain, because DllMain
        // runs under the Windows loader lock during DLL_PROCESS_ATTACH; blocking
        // on a modal MessageBoxW there risks deadlocking other DLLs that are
        // loading concurrently. This thread already runs off the loader lock.
        let title = wide("PirateHook");
        let message = wide(
                "PirateHook version.dll proxy loaded successfully.\n\n\
                 This is early development software. Expect instability.",
        );
        MessageBoxW(
                core::ptr::null_mut(),
                message.as_ptr(),
                title.as_ptr(),
                MB_OK | MB_ICONWARNING | MB_TOPMOST | MB_SETFOREGROUND,
        );

        let _ = real();
        let _ = LoadLibraryW(RUNTIME_DLL.as_ptr());
        0
}

#[unsafe(no_mangle)]
pub extern "system" fn DllMain(hinst: HMODULE, reason: u32, _reserved: *mut c_void) -> BOOL {
        if reason == DLL_PROCESS_ATTACH {
                unsafe {
                        DisableThreadLibraryCalls(hinst);
                        CreateThread(
                                core::ptr::null(),
                                0,
                                Some(bootstrap),
                                core::ptr::null(),
                                0, // dwCreationFlags: THREAD_CREATION_FLAGS is a u32 alias in windows-sys
                                core::ptr::null_mut(),
                        );
                }
        }
        TRUE
}
