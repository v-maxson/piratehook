use core::ffi::c_void;
use std::path::{Path, PathBuf};

use ph_abi::{PH_ABI_VERSION_MAJOR, PhModInfo};
use windows_sys::Win32::Foundation::HMODULE;
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

use crate::log;

#[derive(Default)]
struct Manifest {
        name: String,
        version: String,
        min_sdk_major: u32,
        priority: i64,
}

fn read_manifest(toml_path: &Path) -> Manifest {
        let mut m = Manifest::default();
        if let Ok(text) = std::fs::read_to_string(toml_path) {
                if let Ok(v) = text.parse::<toml::Value>() {
                        let root = v.get("mod").unwrap_or(&v);
                        m.name = root
                                .get("name")
                                .and_then(|x| x.as_str())
                                .unwrap_or("")
                                .into();
                        m.version = root
                                .get("version")
                                .and_then(|x| x.as_str())
                                .unwrap_or("")
                                .into();
                        m.min_sdk_major = root
                                .get("min_sdk_major")
                                .and_then(|x| x.as_integer())
                                .unwrap_or(0) as u32;
                        m.priority = root
                                .get("priority")
                                .and_then(|x| x.as_integer())
                                .unwrap_or(0);
                }
        }
        m
}

fn mods_dir() -> Option<PathBuf> {
        let exe = std::env::current_exe().ok()?;
        Some(exe.parent()?.join("mods"))
}

type ModQueryFn = unsafe extern "C" fn(*mut PhModInfo) -> i32;
type ModLoadFn = unsafe extern "C" fn() -> i32;

pub fn load_all() -> Result<usize, String> {
        let dir = mods_dir().ok_or_else(|| "cannot resolve mods dir".to_string())?;
        if !dir.is_dir() {
                log::info("no mods/ directory; skipping");
                return Ok(0);
        }

        // Collect candidate (dll_path, manifest).
        let mut candidates: Vec<(PathBuf, Manifest)> = Vec::new();
        for entry in std::fs::read_dir(&dir).map_err(|e| e.to_string())? {
                let entry = entry.map_err(|e| e.to_string())?;
                let path = entry.path();
                if path.extension()
                        .and_then(|e| e.to_str())
                        .map(|e| e.eq_ignore_ascii_case("dll"))
                        != Some(true)
                {
                        continue;
                }
                let manifest_path = path.with_extension("toml");
                let manifest = if manifest_path.exists() {
                        read_manifest(&manifest_path)
                } else {
                        let mut m = Manifest::default();
                        m.name = path
                                .file_stem()
                                .and_then(|s| s.to_str())
                                .unwrap_or("")
                                .into();
                        m
                };
                candidates.push((path, manifest));
        }

        // Sort by (priority asc, filename asc). Lower priority loads first.
        candidates.sort_by(|a, b| {
                a.1.priority
                        .cmp(&b.1.priority)
                        .then_with(|| a.0.file_name().cmp(&b.0.file_name()))
        });

        let mut loaded = 0usize;
        for (path, manifest) in candidates {
                if manifest.min_sdk_major != 0 && manifest.min_sdk_major > PH_ABI_VERSION_MAJOR {
                        log::info(&format!(
                                "skip {}: needs SDK major {} > host {}",
                                manifest.name, manifest.min_sdk_major, PH_ABI_VERSION_MAJOR
                        ));
                        continue;
                }
                match unsafe { load_one(&path) } {
                        Ok(()) => {
                                loaded += 1;
                                log::info(&format!("mod ok: {}", manifest.name));
                        }
                        Err(e) => log::error(&format!("mod fail {}: {e}", path.display())),
                }
        }
        Ok(loaded)
}

unsafe fn wide(path: &Path) -> Vec<u16> {
        use std::os::windows::ffi::OsStrExt;
        let mut w: Vec<u16> = path.as_os_str().encode_wide().collect();
        w.push(0);
        w
}

unsafe fn load_one(path: &Path) -> Result<(), String> {
        let w = wide(path);
        let h: HMODULE = LoadLibraryW(w.as_ptr());
        if h.is_null() {
                return Err("LoadLibraryW failed".into());
        }

        // ph_mod_query is optional but recommended: gate on ABI major.
        if let Some(q) = get_proc::<ModQueryFn>(h, b"ph_mod_query\0") {
                let mut info = PhModInfo {
                        abi_major: 0,
                        abi_minor: 0,
                        name: core::ptr::null(),
                        mod_version: core::ptr::null(),
                };
                q(&mut info);
                if info.abi_major != PH_ABI_VERSION_MAJOR {
                        return Err(format!(
                                "ABI mismatch: mod {} host {}",
                                info.abi_major, PH_ABI_VERSION_MAJOR
                        ));
                }
        }

        // ph_mod_load is the required entry point.
        let load = get_proc::<ModLoadFn>(h, b"ph_mod_load\0")
                .ok_or_else(|| "missing export ph_mod_load".to_string())?;
        let rc = load();
        if rc != 0 {
                return Err(format!("ph_mod_load returned {rc}"));
        }
        Ok(())
}

unsafe fn get_proc<T>(h: HMODULE, name: &[u8]) -> Option<T> {
        let p = GetProcAddress(h, name.as_ptr());
        p.map(|f| core::mem::transmute_copy::<_, T>(&(f as *const c_void)))
}
