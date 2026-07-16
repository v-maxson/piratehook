use core::ffi::c_void;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use ph_abi::{PH_EVENT_FIRST_USER_ID, PhEventCallback, PhEventId, PhStatus, PhSubscriptionHandle};

struct Sub {
        id: PhEventId,
        cb: PhEventCallback,
        user_data: usize, // stored as integer; re-cast on dispatch
        alive: bool,
}

struct Events {
        names: HashMap<String, PhEventId>,
        next_id: PhEventId,
        subs: Vec<Sub>,
}
unsafe impl Send for Events {}

static EV: OnceLock<Mutex<Events>> = OnceLock::new();

fn ev() -> &'static Mutex<Events> {
        EV.get_or_init(|| {
                Mutex::new(Events {
                        names: HashMap::new(),
                        next_id: PH_EVENT_FIRST_USER_ID,
                        subs: Vec::new(),
                })
        })
}

pub fn init_builtin() {
        let _ = ev(); // force construction
}

pub fn register(name: &str) -> PhEventId {
        let mut g = ev().lock().unwrap();
        if let Some(id) = g.names.get(name) {
                return *id;
        }
        let id = g.next_id;
        g.next_id += 1;
        g.names.insert(name.to_owned(), id);
        id
}

pub fn subscribe(
        id: PhEventId,
        cb: PhEventCallback,
        user_data: *mut c_void,
) -> PhSubscriptionHandle {
        let mut g = ev().lock().unwrap();
        g.subs.push(Sub {
                id,
                cb,
                user_data: user_data as usize,
                alive: true,
        });
        g.subs.len() // 1-based
}

pub fn unsubscribe(handle: PhSubscriptionHandle) -> PhStatus {
        if handle == 0 {
                return PhStatus::NullArg;
        }
        let mut g = ev().lock().unwrap();
        match g.subs.get_mut(handle - 1) {
                Some(s) => {
                        s.alive = false;
                        PhStatus::Ok
                }
                None => PhStatus::NotFound,
        }
}

/// Emit synchronously. Callbacks run on the caller's thread. We snapshot the
/// subscriber list so a callback may (un)subscribe without deadlocking.
pub fn emit(id: PhEventId, data: *mut c_void) -> PhStatus {
        let snapshot: Vec<(PhEventCallback, usize)> = {
                let g = ev().lock().unwrap();
                g.subs.iter()
                        .filter(|s| s.alive && s.id == id)
                        .map(|s| (s.cb, s.user_data))
                        .collect()
        };
        for (cb, ud) in snapshot {
                cb(id, data, ud as *mut c_void);
        }
        PhStatus::Ok
}
