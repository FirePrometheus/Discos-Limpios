// Sin ventana de consola en la versión final
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod caches;
mod config;
mod dupes;
mod everything;
mod hashcache;
mod jobs;
mod protect;
mod scan;
mod win;

use config::Config;
use jobs::Job;
use protect::Protector;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, RwLock};
use tauri::{Manager, State};

pub struct AppState {
    cfg: RwLock<Config>,
    prot: RwLock<Arc<Protector>>,
    jobs: Mutex<HashMap<String, Arc<Job>>>,
    cfg_dir: PathBuf,
    hashes: Arc<hashcache::HashCache>,
}

impl AppState {
    fn prot(&self) -> Arc<Protector> {
        self.prot.read().unwrap().clone()
    }
    fn cfg(&self) -> Config {
        self.cfg.read().unwrap().clone()
    }
    fn register(&self, job: &Arc<Job>) {
        let mut j = self.jobs.lock().unwrap();
        // conserva solo el último mapa de cada tipo para no acumular memoria
        let kind = job.kind.clone();
        j.retain(|_, v| v.kind != kind || *v.state.lock().unwrap() == "running");
        j.insert(job.id.clone(), job.clone());
    }
    fn job(&self, id: &str) -> Result<Arc<Job>, String> {
        self.jobs.lock().unwrap().get(id).cloned().ok_or_else(|| "trabajo no encontrado".into())
    }
}

#[tauri::command]
async fn drives() -> Result<Vec<win::Drive>, String> {
    Ok(win::list_drives())
}

#[tauri::command]
async fn engine_info(state: State<'_, AppState>) -> Result<Value, String> {
    let v = everything::version();
    Ok(json!({"everything": v, "use_everything": state.cfg().use_everything}))
}

#[tauri::command]
async fn get_config(state: State<'_, AppState>) -> Result<Config, String> {
    Ok(state.cfg())
}

#[tauri::command]
async fn save_config(state: State<'_, AppState>, cfg: Config) -> Result<Config, String> {
    config::save(&state.cfg_dir, &cfg).map_err(|e| e.to_string())?;
    *state.prot.write().unwrap() = Arc::new(Protector::new(&cfg));
    *state.cfg.write().unwrap() = cfg.clone();
    Ok(cfg)
}

#[tauri::command]
async fn protected_reason(state: State<'_, AppState>, path: String) -> Result<Option<String>, String> {
    Ok(state.prot().reason(&path))
}

#[tauri::command]
async fn start_scan(state: State<'_, AppState>, root: String) -> Result<Value, String> {
    if !std::path::Path::new(&root).is_dir() {
        return Err("La carpeta no existe".into());
    }
    let job = Job::new("scan");
    state.register(&job);
    let use_ev = state.cfg().use_everything;
    let j2 = job.clone();
    jobs::spawn(job.clone(), move |job| {
        let t = scan::scan(&root, use_ev, job)?;
        let summary = json!({"engine": t.engine, "nodes": t.nodes.len()});
        *j2.tree.lock().unwrap() = Some(Arc::new(t));
        Ok(summary)
    });
    Ok(job.status(false))
}

#[tauri::command]
async fn tree(state: State<'_, AppState>, job: String, path: Option<String>) -> Result<Value, String> {
    let j = state.job(&job)?;
    let t = j.tree.lock().unwrap().clone().ok_or("sin mapa")?;
    scan::view(&t, path.as_deref(), &state.prot()).ok_or_else(|| "ruta no encontrada en el mapa".into())
}

#[tauri::command]
async fn start_dupes(state: State<'_, AppState>, roots: Vec<String>, min_mb: f64) -> Result<Value, String> {
    let roots: Vec<String> = roots.into_iter().filter(|r| std::path::Path::new(r).is_dir()).collect();
    if roots.is_empty() {
        return Err("Elige al menos una carpeta válida".into());
    }
    let min = ((min_mb.max(0.0)) * 1024.0 * 1024.0) as u64;
    let job = Job::new("dupes");
    state.register(&job);
    let (prot, use_ev, cache) = (state.prot(), state.cfg().use_everything, state.hashes.clone());
    jobs::spawn(job.clone(), move |job| Ok(dupes::find(roots, min.max(1), use_ev, &prot, &cache, job)));
    Ok(job.status(false))
}

#[tauri::command]
async fn start_caches(state: State<'_, AppState>, ages: HashMap<String, i64>) -> Result<Value, String> {
    let job = Job::new("caches");
    state.register(&job);
    let (cfg, prot) = (state.cfg(), state.prot());
    jobs::spawn(job.clone(), move |job| Ok(caches::scan(&cfg, &ages, &prot, job)));
    Ok(job.status(false))
}

#[tauri::command]
async fn clean_cache(state: State<'_, AppState>, id: String, min_age: i64) -> Result<Value, String> {
    let job = Job::new("clean");
    state.register(&job);
    let (cfg, prot) = (state.cfg(), state.prot());
    jobs::spawn(job.clone(), move |job| caches::clean(&cfg, &id, min_age, &prot, job));
    Ok(job.status(false))
}

#[tauri::command]
async fn job_status(state: State<'_, AppState>, id: String) -> Result<Value, String> {
    let j = state.job(&id)?;
    Ok(j.status(j.kind != "scan"))
}

#[tauri::command]
async fn cancel_job(state: State<'_, AppState>, id: String) -> Result<(), String> {
    if let Ok(j) = state.job(&id) {
        j.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    Ok(())
}

#[tauri::command]
async fn trash(state: State<'_, AppState>, paths: Vec<String>) -> Result<win::TrashResult, String> {
    let prot = state.prot();
    let blocked: Vec<String> = paths.iter().filter_map(|p| prot.reason(p).map(|r| format!("{} ({})", p, r))).collect();
    if !blocked.is_empty() {
        return Err(format!("Hay {} elemento(s) protegidos; no se envió nada.", blocked.len()));
    }
    if let Some(m) = paths.iter().find(|p| !std::path::Path::new(p).exists()) {
        return Err(format!("Ya no existe: {}", m));
    }
    Ok(win::send_to_recycle_bin(&paths))
}

#[tauri::command]
async fn open_path(path: String) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    std::process::Command::new("explorer.exe")
        .raw_arg(format!("/select,\"{}\"", path))
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let dir = app.path().app_config_dir().unwrap_or_else(|_| PathBuf::from("."));
            let cfg = config::load(&dir);
            app.manage(AppState {
                prot: RwLock::new(Arc::new(Protector::new(&cfg))),
                cfg: RwLock::new(cfg),
                jobs: Mutex::new(HashMap::new()),
                hashes: Arc::new(hashcache::HashCache::load(dir.join("hashes.json"))),
                cfg_dir: dir,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            drives, engine_info, get_config, save_config, protected_reason, start_scan, tree,
            start_dupes, start_caches, clean_cache, job_status, cancel_job, trash, open_path
        ])
        .run(tauri::generate_context!())
        .expect("no se pudo iniciar Discos+Limpios");
}
