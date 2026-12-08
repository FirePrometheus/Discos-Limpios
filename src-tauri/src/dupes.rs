//! Duplicados: lista por tamaño (desde Everything o recorrido paralelo) y verificación con BLAKE3.
//! Los archivos de OneDrive que están solo en la nube nunca se abren: se comparan por nombre y tamaño.
use crate::everything;
use crate::hashcache::HashCache;
use crate::jobs::Job;
use crate::protect::Protector;
use crate::scan::{key, under_onedrive};
use crate::win;
use rayon::prelude::*;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::io::{Read, Seek, SeekFrom};
use std::os::windows::fs::MetadataExt;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::Mutex;

#[derive(Clone)]
struct F {
    path: String,
    size: u64,
    cloud: bool,
    mtime: f64,
}

fn walk_files(dir: PathBuf, min: u64, job: &Job, out: &Mutex<Vec<F>>) {
    if job.cancelled() {
        return;
    }
    job.progress.set_current(&dir.to_string_lossy());
    let rd = match std::fs::read_dir(&dir) { Ok(r) => r, Err(_) => return };
    let mut subs = Vec::new();
    let mut local = Vec::new();
    for e in rd.flatten() {
        let ft = match e.file_type() { Ok(f) => f, Err(_) => continue };
        if ft.is_symlink() {
            continue;
        }
        if ft.is_dir() {
            let n = e.file_name().to_string_lossy().to_string();
            if n.eq_ignore_ascii_case("$RECYCLE.BIN") || n.eq_ignore_ascii_case("System Volume Information") {
                continue;
            }
            subs.push(e.path());
        } else if ft.is_file() {
            if let Ok(md) = e.metadata() {
                if md.file_size() >= min {
                    local.push(F { path: e.path().to_string_lossy().to_string(), size: md.file_size(),
                                   cloud: win::is_cloud_attr(md.file_attributes()),
                                   mtime: win::filetime_to_unix(md.last_write_time()) });
                }
                job.progress.files.fetch_add(1, Ordering::Relaxed);
            }
        }
    }
    if !local.is_empty() {
        out.lock().unwrap().extend(local);
    }
    subs.into_par_iter().for_each(|s| walk_files(s, min, job, out));
}

fn list_files(roots: &[String], min: u64, use_ev: bool, job: &Job) -> Vec<F> {
    let mut all: Vec<F> = Vec::new();
    let ev_ok = use_ev && everything::version().is_some();
    let od: Vec<String> = ["OneDrive", "OneDriveConsumer", "OneDriveCommercial"].iter()
        .filter_map(|k| std::env::var(k).ok()).map(|p| key(&p)).collect();
    for r in roots {
        if job.cancelled() {
            break;
        }
        let mut done = false;
        if ev_ok {
            job.progress.set_engine("Everything");
            let q = format!("file: {} size:>={}", everything::under_folder(r), min);
            if let Ok(items) = everything::query(&q) {
                let rk = key(r);
                let prefix = if rk.ends_with('\\') { rk.clone() } else { format!("{}\\", rk) };
                let before = all.len();
                for it in items {
                    let k = key(&it.path);
                    if it.is_dir || it.size < min || !k.starts_with(&prefix) || k.contains("\\$recycle.bin\\") {
                        continue;
                    }
                    let cloud = under_onedrive(&k, &od) && win::is_cloud_attr(win::file_attributes(&it.path));
                    all.push(F { path: it.path, size: it.size, cloud, mtime: win::filetime_to_unix(it.mtime_ft) });
                }
                job.progress.files.fetch_add((all.len() - before) as u64, Ordering::Relaxed);
                done = all.len() > before || std::fs::read_dir(r).map(|mut x| x.next().is_none()).unwrap_or(true);
            }
        }
        if !done {
            job.progress.set_engine("recorrido paralelo");
            let m = Mutex::new(Vec::new());
            walk_files(PathBuf::from(r), min, job, &m);
            all.extend(m.into_inner().unwrap());
        }
    }
    // sin repetir si las carpetas elegidas se solapan
    let mut seen = HashSet::new();
    all.retain(|f| seen.insert(key(&f.path)));
    all
}

fn hash_partial(path: &str) -> std::io::Result<[u8; 32]> {
    let mut f = std::fs::File::open(path)?;
    let mut buf = vec![0u8; 65536];
    let mut h = blake3::Hasher::new();
    let n = f.read(&mut buf)?;
    h.update(&buf[..n]);
    if f.seek(SeekFrom::End(-65536)).is_ok() {
        let n = f.read(&mut buf)?;
        h.update(&buf[..n]);
    }
    Ok(*h.finalize().as_bytes())
}

fn hash_full(path: &str, job: &Job) -> std::io::Result<[u8; 32]> {
    let mut f = std::fs::File::open(path)?;
    let mut buf = vec![0u8; 1 << 20];
    let mut h = blake3::Hasher::new();
    loop {
        if job.cancelled() {
            return Err(std::io::Error::new(std::io::ErrorKind::Interrupted, "cancelado"));
        }
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
        job.progress.hashed_bytes.fetch_add(n as u64, Ordering::Relaxed);
    }
    Ok(*h.finalize().as_bytes())
}

fn base_name(p: &str) -> String {
    p.rsplit('\\').next().unwrap_or(p).to_lowercase()
}

fn process_group(size: u64, files: Vec<F>, job: &Job, cache: &HashCache) -> Vec<(bool, Vec<F>)> {
    let (cloud, local): (Vec<F>, Vec<F>) = files.into_iter().partition(|f| f.cloud);
    let mut buckets: Vec<(bool, Vec<F>)> = Vec::new(); // (verificado por hash, archivos)
    if local.len() > 1 || (!local.is_empty() && !cloud.is_empty()) {
        let mut part: HashMap<[u8; 32], Vec<F>> = HashMap::new();
        for f in local {
            if job.cancelled() {
                break;
            }
            let k = key(&f.path);
            let h = match cache.partial(&k, f.size, f.mtime) {
                Some(h) => Some(h),
                None => {
                    job.progress.set_current(&f.path);
                    hash_partial(&f.path).ok().map(|h| { cache.put_partial(&k, f.size, f.mtime, &h); h })
                }
            };
            if let Some(h) = h {
                part.entry(h).or_default().push(f);
            }
        }
        for (_, lst) in part {
            if lst.len() == 1 {
                if !cloud.is_empty() {
                    buckets.push((true, lst));
                }
                continue;
            }
            let mut full: HashMap<[u8; 32], Vec<F>> = HashMap::new();
            for f in lst {
                let k = key(&f.path);
                let h = match cache.full(&k, f.size, f.mtime) {
                    Some(h) => Some(h),
                    None => {
                        job.progress.set_current(&f.path);
                        hash_full(&f.path, job).ok().map(|h| { cache.put_full(&k, f.size, f.mtime, &h); h })
                    }
                };
                if let Some(h) = h {
                    job.progress.hashed.fetch_add(1, Ordering::Relaxed);
                    full.entry(h).or_default().push(f);
                }
            }
            for (_, l) in full {
                buckets.push((true, l));
            }
        }
    }
    // los archivos solo en la nube se agregan al grupo con el mismo nombre (sin abrirlos)
    for c in cloud {
        let name = base_name(&c.path);
        if let Some(b) = buckets.iter_mut().find(|(_, l)| l.iter().any(|x| base_name(&x.path) == name)) {
            b.1.push(c);
        } else if let Some(b) = buckets.iter_mut().find(|(v, l)| !*v && l.iter().all(|x| x.cloud && base_name(&x.path) == name)) {
            b.1.push(c);
        } else {
            buckets.push((false, vec![c]));
        }
    }
    let _ = size;
    buckets.into_iter().filter(|(_, l)| l.len() > 1).collect()
}

pub fn find(roots: Vec<String>, min: u64, use_ev: bool, prot: &Protector, cache: &HashCache, job: &Job) -> Value {
    job.progress.set_phase("listando archivos");
    let files = list_files(&roots, min, use_ev, job);
    let mut by_size: HashMap<u64, Vec<F>> = HashMap::new();
    for f in files {
        by_size.entry(f.size).or_default().push(f);
    }
    let mut cands: Vec<(u64, Vec<F>)> = by_size.into_iter().filter(|(_, v)| v.len() > 1).collect();
    cands.sort_by(|a, b| b.0.cmp(&a.0));
    job.progress.candidates.store(cands.iter().map(|(_, v)| v.len() as u64).sum(), Ordering::Relaxed);
    job.progress.set_phase("comparando contenido");
    // Los grupos que tocan un disco mecánico se leen de a uno (sin saltos del cabezal);
    // los que están solo en SSD se leen en paralelo. Ambos frentes avanzan a la vez.
    let mut hdd_cache: HashMap<char, bool> = HashMap::new();
    let mut is_hdd = |p: &str| -> bool {
        let c = p.chars().next().unwrap_or('C').to_ascii_uppercase();
        *hdd_cache.entry(c).or_insert_with(|| win::drive_is_hdd(c).unwrap_or(false))
    };
    let (mut hdd, mut ssd): (Vec<(u64, Vec<F>)>, Vec<(u64, Vec<F>)>) = (Vec::new(), Vec::new());
    for g in cands {
        if g.1.iter().any(|f| !f.cloud && is_hdd(&f.path)) { hdd.push(g) } else { ssd.push(g) }
    }
    hdd.sort_by(|a, b| a.1[0].path.to_lowercase().cmp(&b.1[0].path.to_lowercase()));
    let run = |g: (u64, Vec<F>)| -> (u64, Vec<(bool, Vec<F>)>) {
        if job.cancelled() { (g.0, vec![]) } else { (g.0, process_group(g.0, g.1, job, cache)) }
    };
    let mut results: Vec<(u64, Vec<(bool, Vec<F>)>)> = Vec::new();
    std::thread::scope(|sc| {
        let h = sc.spawn(|| hdd.into_iter().map(|g| run(g)).collect::<Vec<_>>());
        let pool = rayon::ThreadPoolBuilder::new().num_threads(8).build().unwrap();
        let mut s: Vec<_> = pool.install(|| ssd.into_par_iter().map(|g| run(g)).collect());
        results.append(&mut s);
        results.append(&mut h.join().unwrap_or_default());
    });
    cache.save();
    let mut groups: Vec<Value> = Vec::new();
    let (mut total_reclaim, mut total_dup) = (0u64, 0u64);
    for (size, bs) in results {
        for (hashed, mut lst) in bs {
            lst.sort_by(|a, b| a.path.to_lowercase().cmp(&b.path.to_lowercase()));
            let n_cloud = lst.iter().filter(|f| f.cloud).count() as u64;
            let n_local = lst.len() as u64 - n_cloud;
            let verified = hashed && n_cloud == 0;
            let reclaim = size * if n_cloud > 0 { n_local } else { n_local.saturating_sub(1) };
            total_reclaim += reclaim;
            total_dup += size * (lst.len() as u64 - 1);
            groups.push(json!({
                "size": size, "verified": verified, "reclaimable": reclaim,
                "files": lst.iter().map(|f| json!({"path": f.path, "cloud": f.cloud, "mtime": f.mtime,
                                                    "protected": prot.reason(&f.path)})).collect::<Vec<_>>()
            }));
        }
    }
    let count = groups.len();
    groups.sort_by(|a, b| b["reclaimable"].as_u64().cmp(&a["reclaimable"].as_u64())
        .then(b["size"].as_u64().cmp(&a["size"].as_u64())));
    groups.truncate(5000);
    json!({"roots": roots, "groups": groups, "group_count": count, "total_reclaimable": total_reclaim,
           "total_dup_bytes": total_dup})
}
