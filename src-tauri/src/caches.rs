//! Cachés y temporales: tamaño, lo que se puede limpiar según antigüedad, y envío a la papelera.
use crate::config::Config;
use crate::jobs::Job;
use crate::protect::Protector;
use crate::win;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

pub struct Target {
    pub id: &'static str,
    pub name: &'static str,
    pub path: PathBuf,
    pub min_age: i64,
    pub note: &'static str,
}

fn cargo_home() -> PathBuf {
    std::env::var("CARGO_HOME").map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(std::env::var("USERPROFILE").unwrap_or_default()).join(".cargo"))
}

pub fn targets(cfg: &Config) -> Vec<Target> {
    let la = PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default());
    let tmp = PathBuf::from(std::env::var("TEMP").unwrap_or_default());
    let sysroot = PathBuf::from(std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into()));
    let (nv, ta) = (cfg.nvidia_min_age_days, cfg.temp_min_age_days);
    vec![
        Target { id: "temp", name: "Temporales de usuario", path: tmp, min_age: ta,
                 note: "Archivos temporales de programas. Se respetan los recientes (en uso)." },
        Target { id: "wintemp", name: "Temporales de Windows", path: sysroot.join("Temp"), min_age: ta,
                 note: "Puede requerir permisos de administrador; lo que no se pueda, se omite." },
        Target { id: "npm", name: "Caché de npm", path: la.join("npm-cache"), min_age: 0,
                 note: "Paquetes de Node descargados; se vuelven a bajar si hacen falta." },
        Target { id: "pip", name: "Caché de pip", path: la.join("pip").join("cache"), min_age: 0,
                 note: "Paquetes de Python descargados." },
        Target { id: "cargo", name: "Caché de descargas de Rust (cargo)", path: cargo_home().join("registry").join("cache"), min_age: 30,
                 note: "Paquetes de Rust ya descargados; se vuelven a bajar al compilar si faltan." },
        Target { id: "nvdx", name: "NVIDIA DXCache (shaders DirectX)", path: la.join("NVIDIA").join("DXCache"), min_age: nv,
                 note: "Se regeneran; el juego compila shaders de nuevo la próxima vez." },
        Target { id: "nvgl", name: "NVIDIA GLCache (shaders OpenGL)", path: la.join("NVIDIA").join("GLCache"), min_age: nv,
                 note: "Igual que DXCache, para juegos OpenGL/Vulkan." },
        Target { id: "d3d", name: "Caché de shaders de DirectX (Windows)", path: la.join("D3DSCache"), min_age: 90,
                 note: "Se regenera automáticamente." },
        Target { id: "crash", name: "Volcados de errores (CrashDumps)", path: la.join("CrashDumps"), min_age: 0,
                 note: "Informes de cierres inesperados de programas." },
    ]
}

/// Recorre `dir` y llama a `f(ruta, tamaño, edad_en_días)` por archivo.
fn each_file(dir: &Path, f: &mut dyn FnMut(&Path, u64, f64)) {
    let rd = match std::fs::read_dir(dir) { Ok(r) => r, Err(_) => return };
    let now = SystemTime::now();
    for e in rd.flatten() {
        let ft = match e.file_type() { Ok(t) => t, Err(_) => continue };
        if ft.is_symlink() {
            continue;
        }
        let p = e.path();
        if ft.is_dir() {
            each_file(&p, f);
        } else if let Ok(md) = e.metadata() {
            let age = md.modified().ok().and_then(|m| now.duration_since(m).ok())
                .unwrap_or(Duration::ZERO).as_secs_f64() / 86400.0;
            f(&p, md.len(), age);
        }
    }
}

pub fn scan(cfg: &Config, ages: &HashMap<String, i64>, prot: &Protector, job: &Job) -> Value {
    let mut out = Vec::new();
    for t in targets(cfg) {
        if job.cancelled() {
            break;
        }
        let age = *ages.get(t.id).unwrap_or(&t.min_age);
        let exists = t.path.is_dir();
        let (mut total, mut files, mut elig, mut elig_n) = (0u64, 0u64, 0u64, 0u64);
        if exists {
            job.progress.set_current(&t.path.to_string_lossy());
            each_file(&t.path, &mut |p, size, days| {
                total += size;
                files += 1;
                if days >= age as f64 && prot.reason(&p.to_string_lossy()).is_none() {
                    elig += size;
                    elig_n += 1;
                }
            });
        }
        out.push(json!({"id": t.id, "name": t.name, "path": t.path, "min_age": age, "note": t.note, "exists": exists,
                        "total": total, "files": files, "eligible": elig, "eligible_files": elig_n}));
    }
    let bins: Vec<Value> = win::list_drives().iter()
        .map(|d| json!({"drive": d.root, "size": win::recycle_bin_size(&d.root)})).collect();
    json!({"targets": out, "bins": bins})
}

pub fn clean(cfg: &Config, id: &str, min_age: i64, prot: &Protector, job: &Job) -> Result<Value, String> {
    let t = targets(cfg).into_iter().find(|t| t.id == id).ok_or("caché no encontrada")?;
    if !t.path.is_dir() {
        return Err("la carpeta no existe".into());
    }
    let mut list = Vec::new();
    let mut bytes = 0u64;
    each_file(&t.path, &mut |p, size, days| {
        let s = p.to_string_lossy().to_string();
        if days >= min_age as f64 && prot.reason(&s).is_none() && s.len() < 259 {
            list.push(s);
            bytes += size;
        }
    });
    job.progress.set_current(&format!("enviando {} archivos a la papelera", list.len()));
    let r = win::send_to_recycle_bin(&list);
    Ok(json!({"ok": r.ok, "count": r.count, "errors": r.errors, "bytes": if r.ok { Some(bytes) } else { None }, "name": t.name}))
}
