//! Consulta el índice de Everything (voidtools) mediante Everything64.dll, si está disponible.
//! Si Everything no está corriendo o la DLL no existe, la app usa su propio recorrido paralelo.
use libloading::{Library, Symbol};
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

const REQ_FULL_PATH: u32 = 0x0000_0004;
const REQ_SIZE: u32 = 0x0000_0010;
const REQ_DATE_MODIFIED: u32 = 0x0000_0040;

pub struct EvItem {
    pub path: String,
    pub is_dir: bool,
    pub size: u64,
    pub mtime_ft: u64,
}

struct Ev {
    lib: Library,
}

static EV: OnceLock<Option<Mutex<Ev>>> = OnceLock::new();

fn dll_candidates() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            v.push(d.join("Everything64.dll"));
            v.push(d.join("sdk").join("Everything64.dll"));
        }
    }
    v
}

fn get() -> Option<&'static Mutex<Ev>> {
    EV.get_or_init(|| {
        for p in dll_candidates() {
            if p.exists() {
                if let Ok(lib) = unsafe { Library::new(&p) } {
                    return Some(Mutex::new(Ev { lib }));
                }
            }
        }
        None
    })
    .as_ref()
}

/// Versión de Everything si responde ("1.4.1.1026"), o None.
pub fn version() -> Option<String> {
    let ev = get()?.lock().ok()?;
    unsafe {
        let maj: Symbol<unsafe extern "system" fn() -> u32> = ev.lib.get(b"Everything_GetMajorVersion\0").ok()?;
        let min: Symbol<unsafe extern "system" fn() -> u32> = ev.lib.get(b"Everything_GetMinorVersion\0").ok()?;
        let rev: Symbol<unsafe extern "system" fn() -> u32> = ev.lib.get(b"Everything_GetRevision\0").ok()?;
        let db: Symbol<unsafe extern "system" fn() -> i32> = ev.lib.get(b"Everything_IsDBLoaded\0").ok()?;
        let (a, b, c) = (maj(), min(), rev());
        if a == 0 && b == 0 && c == 0 {
            return None;
        }
        if db() == 0 {
            return None;
        }
        Some(format!("{}.{}.{}", a, b, c))
    }
}

/// Ejecuta una búsqueda y devuelve todos los resultados (carpetas y archivos).
pub fn query(search: &str) -> Result<Vec<EvItem>, String> {
    let ev = get().ok_or("Everything64.dll no encontrada")?.lock().map_err(|_| "bloqueo")?;
    unsafe {
        let l = &ev.lib;
        let set_search: Symbol<unsafe extern "system" fn(*const u16)> = l.get(b"Everything_SetSearchW\0").map_err(|e| e.to_string())?;
        let set_flags: Symbol<unsafe extern "system" fn(u32)> = l.get(b"Everything_SetRequestFlags\0").map_err(|e| e.to_string())?;
        let set_match_path: Symbol<unsafe extern "system" fn(i32)> = l.get(b"Everything_SetMatchPath\0").map_err(|e| e.to_string())?;
        let do_query: Symbol<unsafe extern "system" fn(i32) -> i32> = l.get(b"Everything_QueryW\0").map_err(|e| e.to_string())?;
        let last_err: Symbol<unsafe extern "system" fn() -> u32> = l.get(b"Everything_GetLastError\0").map_err(|e| e.to_string())?;
        let num: Symbol<unsafe extern "system" fn() -> u32> = l.get(b"Everything_GetNumResults\0").map_err(|e| e.to_string())?;
        let full: Symbol<unsafe extern "system" fn(u32, *mut u16, u32) -> u32> = l.get(b"Everything_GetResultFullPathNameW\0").map_err(|e| e.to_string())?;
        let size: Symbol<unsafe extern "system" fn(u32, *mut i64) -> i32> = l.get(b"Everything_GetResultSize\0").map_err(|e| e.to_string())?;
        let date: Symbol<unsafe extern "system" fn(u32, *mut u64) -> i32> = l.get(b"Everything_GetResultDateModified\0").map_err(|e| e.to_string())?;
        let is_folder: Symbol<unsafe extern "system" fn(u32) -> i32> = l.get(b"Everything_IsFolderResult\0").map_err(|e| e.to_string())?;
        let reset: Symbol<unsafe extern "system" fn()> = l.get(b"Everything_Reset\0").map_err(|e| e.to_string())?;

        let w = crate::win::wide(search);
        set_search(w.as_ptr());
        set_match_path(1);
        set_flags(REQ_FULL_PATH | REQ_SIZE | REQ_DATE_MODIFIED);
        if do_query(1) == 0 {
            let e = last_err();
            reset();
            return Err(format!("Everything no respondió (error {})", e));
        }
        let n = num();
        let mut out = Vec::with_capacity(n as usize);
        let mut buf = vec![0u16; 32768];
        for i in 0..n {
            let len = full(i, buf.as_mut_ptr(), buf.len() as u32) as usize;
            let path = String::from_utf16_lossy(&buf[..len.min(buf.len())]);
            let dir = is_folder(i) != 0;
            let mut sz: i64 = 0;
            if !dir {
                size(i, &mut sz);
            }
            let mut ft: u64 = 0;
            date(i, &mut ft);
            out.push(EvItem { path, is_dir: dir, size: sz.max(0) as u64, mtime_ft: ft });
        }
        reset();
        Ok(out)
    }
}

/// Texto de búsqueda para "todo lo que está bajo esta carpeta".
pub fn under_folder(root: &str) -> String {
    let mut r = root.trim_end_matches('\\').to_string();
    r.push('\\');
    format!("\"{}\"", r)
}
