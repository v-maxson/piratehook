use std::ffi::c_void;

use ph_abi::PhStatus;
use windows_sys::Win32::{
        Foundation::HMODULE,
        System::{
                LibraryLoader::GetModuleHandleA,
                Memory::{PAGE_PROTECTION_FLAGS, VirtualProtect},
                ProcessStatus::{GetModuleInformation, MODULEINFO},
                Threading::GetCurrentProcess,
        },
};

pub fn module_bounds(name: &str) -> (usize, usize) {
        let mut cname: Vec<u8> = name.bytes().collect();
        cname.push(0);

        unsafe {
                let h: HMODULE = GetModuleHandleA(cname.as_ptr());
                if h.is_null() {
                        return (0, 0);
                }

                let mut info = MODULEINFO {
                        lpBaseOfDll: core::ptr::null_mut(),
                        SizeOfImage: 0,
                        EntryPoint: core::ptr::null_mut(),
                };

                if GetModuleInformation(
                        GetCurrentProcess(),
                        h,
                        &mut info,
                        core::mem::size_of::<MODULEINFO>() as u32,
                ) == 0
                {
                        return (h as usize, 0);
                }

                (info.lpBaseOfDll as usize, info.SizeOfImage as usize)
        }
}

pub unsafe fn read(addr: usize, buf: *mut u8, len: usize) -> PhStatus {
        if addr == 0 || buf.is_null() {
                return PhStatus::NullArg;
        }

        core::ptr::copy_nonoverlapping(addr as *const u8, buf, len);
        PhStatus::Ok
}

pub unsafe fn write(addr: usize, buf: *const u8, len: usize) -> PhStatus {
        if addr == 0 || buf.is_null() {
                return PhStatus::NullArg;
        }

        core::ptr::copy_nonoverlapping(buf, addr as *mut u8, len);
        PhStatus::Ok
}

pub unsafe fn protect(addr: usize, len: usize, prot: u32, old_out: *mut u32) -> PhStatus {
        if addr == 0 || old_out.is_null() {
                return PhStatus::NullArg;
        }

        let mut old: PAGE_PROTECTION_FLAGS = 0;
        let ok = VirtualProtect(
                addr as *const c_void,
                len,
                prot as PAGE_PROTECTION_FLAGS,
                &mut old,
        );

        if ok == 0 {
                return PhStatus::ProtectFailed;
        }

        *old_out = old as u32;
        PhStatus::Ok
}
