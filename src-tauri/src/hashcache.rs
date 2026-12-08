//! Caché persistente de hashes: si un archivo no cambió (mismo tamaño y fecha), no se vuelve a leer.
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

#[derive(Serialize, Deserialize, Clone, Default)]
struct Entry {
    s: u64,
    m: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    p: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    f: Option<String>,
}

pub struct HashCache {
    map: Mutex<HashMap<String, Entry>>,
    path: PathBuf,
    dirty: AtomicBool,
}

fn decode(h: &str) -> Option<[u8; 32]> {
    blake3::Hash::from_hex(h).ok().map(|x| *x.as_bytes())
}

fn encode(b: &[u8; 32]) -> String {
    blake3::Hash::from_bytes(*b).to_hex().to_string()
}

impl HashCache {
    pub fn load(path: PathBuf) -> Self {
        let map = std::fs::read(&path).ok()
            .and_then(|b| serde_json::from_slice::<HashMap<String, Entry>>(&b).ok())
            .unwrap_or_default();
        HashCache { map: Mutex::new(map), path, dirty: AtomicBool::new(false) }
    }

    fn get(&self, key: &str, size: u64, mtime: f64) -> Option<Entry> {
        let m = self.map.lock().unwrap();
        m.get(key).filter(|e| e.s == size && (e.m - mtime).abs() < 0.001).cloned()
    }

    pub fn partial(&self, key: &str, size: u64, mtime: f64) -> Option<[u8; 32]> {
        self.get(key, size, mtime).and_then(|e| e.p).and_then(|h| decode(&h))
    }

    pub fn full(&self, key: &str, size: u64, mtime: f64) -> Option<[u8; 32]> {
        self.get(key, size, mtime).and_then(|e| e.f).and_then(|h| decode(&h))
    }

    fn put(&self, key: &str, size: u64, mtime: f64, partial: Option<&[u8; 32]>, full: Option<&[u8; 32]>) {
        let mut m = self.map.lock().unwrap();
        let e = m.entry(key.to_string()).or_default();
        if e.s != size || (e.m - mtime).abs() >= 0.001 {
            *e = Entry { s: size, m: mtime, p: None, f: None };
        }
        if let Some(p) = partial { e.p = Some(encode(p)); }
        if let Some(f) = full { e.f = Some(encode(f)); }
        self.dirty.store(true, Ordering::Relaxed);
    }

    pub fn put_partial(&self, key: &str, size: u64, mtime: f64, h: &[u8; 32]) {
        self.put(key, size, mtime, Some(h), None)
    }

    pub fn put_full(&self, key: &str, size: u64, mtime: f64, h: &[u8; 32]) {
        self.put(key, size, mtime, None, Some(h))
    }

    pub fn save(&self) {
        if !self.dirty.swap(false, Ordering::Relaxed) {
            return;
        }
        let m = self.map.lock().unwrap();
        if let Ok(b) = serde_json::to_vec(&*m) {
            if let Some(d) = self.path.parent() {
                let _ = std::fs::create_dir_all(d);
            }
            let tmp = self.path.with_extension("tmp");
            if std::fs::write(&tmp, b).is_ok() {
                let _ = std::fs::rename(&tmp, &self.path);
            }
        }
    }
}
