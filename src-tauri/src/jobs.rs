//! Trabajos en segundo plano con progreso consultable desde la interfaz.
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

#[derive(Default)]
pub struct Progress {
    pub files: AtomicU64,
    pub dirs: AtomicU64,
    pub bytes: AtomicU64,
    pub candidates: AtomicU64,
    pub hashed: AtomicU64,
    pub hashed_bytes: AtomicU64,
    pub phase: Mutex<String>,
    pub current: Mutex<String>,
    pub engine: Mutex<String>,
}

impl Progress {
    pub fn set_current(&self, s: &str) {
        if let Ok(mut c) = self.current.try_lock() {
            c.clear();
            c.push_str(s);
        }
    }
    pub fn set_phase(&self, s: &str) {
        *self.phase.lock().unwrap() = s.to_string();
    }
    pub fn set_engine(&self, s: &str) {
        *self.engine.lock().unwrap() = s.to_string();
    }
    fn to_json(&self) -> Value {
        let l = |a: &AtomicU64| a.load(Ordering::Relaxed);
        json!({
            "files": l(&self.files), "dirs": l(&self.dirs), "bytes": l(&self.bytes),
            "candidates": l(&self.candidates), "hashed": l(&self.hashed), "hashed_bytes": l(&self.hashed_bytes),
            "phase": self.phase.lock().unwrap().clone(),
            "current": self.current.lock().map(|c| c.clone()).unwrap_or_default(),
            "engine": self.engine.lock().unwrap().clone(),
        })
    }
}

pub struct Job {
    pub id: String,
    pub kind: String,
    pub state: Mutex<String>,
    pub error: Mutex<Option<String>>,
    pub result: Mutex<Option<Value>>,
    pub tree: Mutex<Option<Arc<crate::scan::Tree>>>,
    pub cancel: AtomicBool,
    pub progress: Progress,
    pub started: Instant,
}

impl Job {
    pub fn new(kind: &str) -> Arc<Job> {
        let id = format!("{:x}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos()).unwrap_or(0));
        Arc::new(Job {
            id, kind: kind.into(), state: Mutex::new("running".into()), error: Mutex::new(None),
            result: Mutex::new(None), tree: Mutex::new(None), cancel: AtomicBool::new(false),
            progress: Progress::default(), started: Instant::now(),
        })
    }
    pub fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }
    pub fn status(&self, with_result: bool) -> Value {
        let state = self.state.lock().unwrap().clone();
        let mut v = json!({
            "id": self.id, "kind": self.kind, "state": state,
            "progress": self.progress.to_json(), "error": self.error.lock().unwrap().clone(),
            "elapsed": (self.started.elapsed().as_secs_f64() * 10.0).round() / 10.0,
        });
        if with_result && state != "running" {
            v["result"] = self.result.lock().unwrap().clone().unwrap_or(Value::Null);
        }
        v
    }
}

/// Ejecuta `f` en un hilo y registra su resultado en el trabajo.
pub fn spawn<F>(job: Arc<Job>, f: F)
where
    F: FnOnce(&Job) -> Result<Value, String> + Send + 'static,
{
    std::thread::spawn(move || {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(&job)));
        let state = match r {
            Ok(Ok(v)) => {
                *job.result.lock().unwrap() = Some(v);
                if job.cancelled() { "cancelled" } else { "done" }
            }
            Ok(Err(e)) => {
                *job.error.lock().unwrap() = Some(e);
                "error"
            }
            Err(_) => {
                *job.error.lock().unwrap() = Some("error interno inesperado".into());
                "error"
            }
        };
        *job.state.lock().unwrap() = state.into();
    });
}
