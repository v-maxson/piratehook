use std::{
        fs::{self, File, OpenOptions},
        io::Write,
        path::PathBuf,
        sync::{Mutex, OnceLock},
        time::{SystemTime, UNIX_EPOCH},
};

use ph_abi::PhLogLevel;

const MAX_BYTES: u64 = 4 * 1024 * 1024;

static LOG: OnceLock<Mutex<Option<File>>> = OnceLock::new();

fn log_path() -> PathBuf {
        std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|d| d.to_path_buf()))
                .unwrap_or_else(|| PathBuf::from("."))
                .join("piratehook.log")
}

pub fn init() {
        let path = log_path();

        if let Ok(meta) = fs::metadata(&path) {
                if meta.len() > MAX_BYTES {
                        let _ = fs::rename(&path, path.with_extension("log.1"));
                }
        }

        let file = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&path)
                .ok();
        let _ = LOG.set(Mutex::new(file));
}

fn stamp() -> u64 {
        SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0)
}

pub fn write(level: PhLogLevel, msg: &str) {
        let tag = match level {
                PhLogLevel::Trace => "TRACE",
                PhLogLevel::Debug => "DEBUG",
                PhLogLevel::Info => "INFO",
                PhLogLevel::Warn => "WARN",
                PhLogLevel::Error => "ERROR",
        };

        if let Some(cell) = LOG.get() {
                if let Ok(mut guard) = cell.lock() {
                        if let Some(f) = guard.as_mut() {
                                let _ = writeln!(f, "[{}][{}] {}", stamp(), tag, msg);
                                let _ = f.flush();
                        }
                }
        }
}

pub fn trace(m: &str) {
        write(PhLogLevel::Trace, m)
}

pub fn debug(m: &str) {
        write(PhLogLevel::Debug, m)
}

pub fn info(m: &str) {
        write(PhLogLevel::Info, m)
}

pub fn warn(m: &str) {
        write(PhLogLevel::Warn, m)
}

pub fn error(m: &str) {
        write(PhLogLevel::Error, m)
}
