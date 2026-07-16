use core::ffi::c_void;

use ph_abi::PhGameVersion;
use windows_sys::Win32::Storage::FileSystem::{
        GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW,
};

#[repr(C)]
struct VsFixedFileInfo {
        signature: u32,
        struc_version: u32,
        file_version_ms: u32,
        file_version_ls: u32,
        product_version_ms: u32,
        product_version_ls: u32,
        file_flags_mask: u32,
        file_flags: u32,
        file_os: u32,
        file_type: u32,
        file_subtype: u32,
        file_date_ms: u32,
        file_date_ls: u32,
}

fn exe_path_wide() -> Option<Vec<u16>> {
        let p = std::env::current_exe().ok()?;
        let mut w: Vec<u16> = p.as_os_str().encode_wide().collect();

        w.push(0);

        Some(w)
}
use std::os::windows::ffi::OsStrExt;

pub fn game_version() -> PhGameVersion {
        let mut out = PhGameVersion::default();
        let Some(path) = exe_path_wide() else {
                return out;
        };

        unsafe {
                let mut dummy = 0u32;
                let size = GetFileVersionInfoSizeW(path.as_ptr(), &mut dummy);

                if size == 0 {
                        return out;
                }

                let mut buf = vec![0u8; size as usize];
                if GetFileVersionInfoW(path.as_ptr(), 0, size, buf.as_mut_ptr() as *mut c_void) == 0
                {
                        return out;
                }

                // Query the root "\" block for VS_FIXEDFILEINFO.
                let sub: [u16; 2] = [b'\\' as u16, 0];
                let mut ptr: *mut c_void = core::ptr::null_mut();
                let mut len = 0u32;
                if VerQueryValueW(
                        buf.as_ptr() as *const c_void,
                        sub.as_ptr(),
                        &mut ptr,
                        &mut len,
                ) == 0 || ptr.is_null()
                {
                        return out;
                }

                let ffi = &*(ptr as *const VsFixedFileInfo);
                out.major = (ffi.file_version_ms >> 16) as u16;
                out.minor = (ffi.file_version_ms & 0xFFFF) as u16;
                out.build = (ffi.file_version_ls >> 16) as u16;
                out.revision = (ffi.file_version_ls & 0xFFFF) as u16;
                out.valid = 1;
        }
        out
}
