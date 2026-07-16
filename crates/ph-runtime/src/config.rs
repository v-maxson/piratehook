use std::sync::{Mutex, OnceLock};

use ph_abi::PhConfigHandle;
use toml::Value;

static REGISTRY: OnceLock<Mutex<Vec<Option<Value>>>> = OnceLock::new();

fn registry() -> &'static Mutex<Vec<Option<Value>>> {
        REGISTRY.get_or_init(|| Mutex::new(Vec::new()))
}

pub fn load(path: &str) -> PhConfigHandle {
        let text = match std::fs::read_to_string(path) {
                Ok(t) => t,
                Err(_) => return 0,
        };

        let value: Value = match text.parse() {
                Ok(v) => v,
                Err(_) => todo!(),
        };

        let mut reg = registry().lock().unwrap();
        reg.push(Some(value));
        reg.len()
}

pub fn free(handle: PhConfigHandle) {
        if handle == 0 {
                return;
        }

        let mut reg = registry().lock().unwrap();
        if let Some(slot) = reg.get_mut(handle - 1) {
                *slot = None
        }
}

fn lookup<'a>(root: &'a Value, key: &str) -> Option<&'a Value> {
        let mut cur = root;
        for part in key.split('.') {
                cur = cur.get(part)?;
        }
        Some(cur)
}

pub fn get_string(handle: PhConfigHandle, key: &str) -> Option<String> {
        let reg = registry().lock().unwrap();
        let v = reg.get(handle.checked_sub(1)?)?.as_ref()?;
        lookup(v, key)?.as_str().map(|s| s.to_owned())
}

pub fn get_i64(handle: PhConfigHandle, key: &str) -> Option<i64> {
        let reg = registry().lock().unwrap();
        let v = reg.get(handle.checked_sub(1)?)?.as_ref()?;
        lookup(v, key)?.as_integer()
}

pub fn get_bool(handle: PhConfigHandle, key: &str) -> Option<bool> {
        let reg = registry().lock().unwrap();
        let v = reg.get(handle.checked_sub(1)?)?.as_ref()?;
        lookup(v, key)?.as_bool()
}
