//! Mapa de uso: árbol de carpetas con tamaños, construido desde Everything o con un recorrido paralelo.
use crate::everything;
use crate::jobs::Job;
use crate::protect::Protector;
use crate::win;
use rayon::prelude::*;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::os::windows::fs::MetadataExt;
use std::path::PathBuf;
use std::sync::atomic::Ordering;

pub const TOP: usize = 40;

#[derive(Clone, Serialize)]
pub struct TopFile {
    pub name: String,
    pub size: u64,
    pub cloud: bool,
    pub mtime: f64,
}

pub struct Node {
    pub path: String,
    pub name: String,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    pub size: u64,
    pub local: u64,
    pub cloud: u64,
    pub files: u64,
    pub own_files: u64,
    pub own_size: u64,
    pub top: Vec<TopFile>,
}

pub struct Tree {
    pub root: usize,
    pub nodes: Vec<Node>,
    pub index: HashMap<String, usize>,
    pub engine: String,
}

pub fn key(p: &str) -> String {
    let mut s = p.replace('/', "\\").to_lowercase();
    while s.len() > 3 && s.ends_with('\\') {
        s.pop();
    }
    s
}

fn name_of(p: &str) -> String {
    let t = p.trim_end_matches('\\');
    match t.rfind('\\') {
        Some(i) if i + 1 < t.len() => t[i + 1..].to_string(),
        _ => p.to_string(),
    }
}

fn parent_of(p: &str) -> Option<String> {
    let t = p.trim_end_matches('\\');
    let i = t.rfind('\\')?;
    let par = &t[..i];
    if par.len() == 2 && par.ends_with(':') {
        Some(format!("{}\\", par))
    } else if par.is_empty() {
        None
    } else {
        Some(par.to_string())
    }
}

fn onedrive_roots() -> Vec<String> {
    ["OneDrive", "OneDriveConsumer", "OneDriveCommercial"].iter()
        .filter_map(|k| std::env::var(k).ok()).map(|p| key(&p)).collect()
}

pub fn under_onedrive(k: &str, roots: &[String]) -> bool {
    roots.iter().any(|r| k.starts_with(r.as_str()))
}

impl Tree {
    fn new_node(path: &str, parent: Option<usize>) -> Node {
        Node { path: path.to_string(), name: name_of(path), parent, children: vec![], size: 0, local: 0,
               cloud: 0, files: 0, own_files: 0, own_size: 0, top: vec![] }
    }

    fn ensure_dir(&mut self, path: &str) -> usize {
        // crea la carpeta y sus padres que falten (el padre siempre queda con índice menor)
        let mut chain: Vec<String> = Vec::new();
        let mut cur = path.to_string();
        let found = loop {
            if let Some(&i) = self.index.get(&key(&cur)) {
                break i;
            }
            chain.push(cur.clone());
            match parent_of(&cur) {
                Some(p) => cur = p,
                None => break self.root,
            }
        };
        let mut parent = found;
        for p in chain.into_iter().rev() {
            let idx = self.nodes.len();
            self.nodes.push(Tree::new_node(&p, Some(parent)));
            self.nodes[parent].children.push(idx);
            self.index.insert(key(&p), idx);
            parent = idx;
        }
        parent
    }

    /// Suma los totales de abajo hacia arriba y recorta la lista de archivos grandes.
    fn finalize(&mut self) {
        for n in self.nodes.iter_mut() {
            n.top.sort_by(|a, b| b.size.cmp(&a.size));
            n.top.truncate(TOP);
        }
        for i in (0..self.nodes.len()).rev() {
            if let Some(p) = self.nodes[i].parent {
                let (s, l, c, f) = { let n = &self.nodes[i]; (n.size, n.local, n.cloud, n.files) };
                let pn = &mut self.nodes[p];
                pn.size += s;
                pn.local += l;
                pn.cloud += c;
                pn.files += f;
            }
        }
    }
}

// ---------------- Motor 1: Everything ----------------
fn from_everything(root: &str, job: &Job) -> Result<Tree, String> {
    job.progress.set_phase("consultando el índice de Everything");
    let items = everything::query(&everything::under_folder(root))?;
    let root_k = key(root);
    let prefix = if root_k.ends_with('\\') { root_k.clone() } else { format!("{}\\", root_k) };
    let od = onedrive_roots();
    let mut t = Tree { root: 0, nodes: vec![Tree::new_node(root, None)], index: HashMap::new(), engine: "Everything".into() };
    t.index.insert(root_k.clone(), 0);
    job.progress.set_phase("armando el mapa");
    for it in items {
        if job.cancelled() {
            break;
        }
        let k = key(&it.path);
        if !k.starts_with(&prefix) || k == root_k {
            continue;
        }
        if it.is_dir {
            t.ensure_dir(&it.path);
            job.progress.dirs.fetch_add(1, Ordering::Relaxed);
            continue;
        }
        let parent = match parent_of(&it.path) { Some(p) => p, None => continue };
        let pi = t.ensure_dir(&parent);
        let cloud = under_onedrive(&k, &od) && win::is_cloud_attr(win::file_attributes(&it.path));
        let n = &mut t.nodes[pi];
        n.own_files += 1;
        n.own_size += it.size;
        n.size += it.size;
        n.files += 1;
        if cloud { n.cloud += it.size } else { n.local += it.size }
        n.top.push(TopFile { name: name_of(&it.path), size: it.size, cloud, mtime: win::filetime_to_unix(it.mtime_ft) });
        if n.top.len() > TOP * 8 {
            n.top.sort_by(|a, b| b.size.cmp(&a.size));
            n.top.truncate(TOP);
        }
        job.progress.files.fetch_add(1, Ordering::Relaxed);
        job.progress.bytes.fetch_add(it.size, Ordering::Relaxed);
    }
    t.finalize();
    Ok(t)
}

// ---------------- Motor 2: recorrido paralelo ----------------
struct DirOut {
    path: String,
    own_files: u64,
    own_size: u64,
    own_local: u64,
    own_cloud: u64,
    top: Vec<TopFile>,
    subs: Vec<DirOut>,
}

fn walk_dir(path: PathBuf, job: &Job) -> DirOut {
    let mut out = DirOut { path: path.to_string_lossy().to_string(), own_files: 0, own_size: 0, own_local: 0,
                           own_cloud: 0, top: vec![], subs: vec![] };
    if job.cancelled() {
        return out;
    }
    job.progress.dirs.fetch_add(1, Ordering::Relaxed);
    job.progress.set_current(&out.path);
    let rd = match std::fs::read_dir(&path) { Ok(r) => r, Err(_) => return out };
    let mut subdirs = Vec::new();
    for e in rd.flatten() {
        let ft = match e.file_type() { Ok(f) => f, Err(_) => continue };
        if ft.is_symlink() {
            continue;
        }
        if ft.is_dir() {
            if e.file_name().to_string_lossy().eq_ignore_ascii_case("System Volume Information") {
                continue;
            }
            subdirs.push(e.path());
        } else if ft.is_file() {
            let md = match e.metadata() { Ok(m) => m, Err(_) => continue };
            let size = md.file_size();
            let cloud = win::is_cloud_attr(md.file_attributes());
            out.own_files += 1;
            out.own_size += size;
            if cloud { out.own_cloud += size } else { out.own_local += size }
            out.top.push(TopFile { name: e.file_name().to_string_lossy().to_string(), size, cloud,
                                   mtime: win::filetime_to_unix(md.last_write_time()) });
            job.progress.files.fetch_add(1, Ordering::Relaxed);
            job.progress.bytes.fetch_add(size, Ordering::Relaxed);
        }
    }
    out.top.sort_by(|a, b| b.size.cmp(&a.size));
    out.top.truncate(TOP);
    out.subs = subdirs.into_par_iter().map(|p| walk_dir(p, job)).collect();
    out
}

fn flatten(t: &mut Tree, d: DirOut, parent: Option<usize>) -> usize {
    let idx = t.nodes.len();
    let mut n = Tree::new_node(&d.path, parent);
    n.own_files = d.own_files;
    n.own_size = d.own_size;
    n.size = d.own_size;
    n.local = d.own_local;
    n.cloud = d.own_cloud;
    n.files = d.own_files;
    n.top = d.top;
    t.index.insert(key(&d.path), idx);
    t.nodes.push(n);
    if let Some(p) = parent {
        t.nodes[p].children.push(idx);
    }
    for s in d.subs {
        flatten(t, s, Some(idx));
    }
    idx
}

fn from_walk(root: &str, job: &Job) -> Tree {
    job.progress.set_phase("recorriendo carpetas en paralelo");
    let d = walk_dir(PathBuf::from(root), job);
    let mut t = Tree { root: 0, nodes: vec![], index: HashMap::new(), engine: "recorrido paralelo".into() };
    flatten(&mut t, d, None);
    // los totales se suman en finalize (los padres tienen índice menor que sus hijos)
    t.finalize();
    t
}

pub fn scan(root: &str, use_everything: bool, job: &Job) -> Result<Tree, String> {
    if use_everything && everything::version().is_some() {
        job.progress.set_engine("Everything");
        match from_everything(root, job) {
            Ok(t) if t.nodes[t.root].files > 0 || t.nodes.len() > 1 => return Ok(t),
            Ok(_) => {
                // nada en el índice: puede que Everything no indexe esa unidad
                let empty = std::fs::read_dir(root).map(|mut r| r.next().is_none()).unwrap_or(true);
                if empty {
                    return Ok(from_walk(root, job));
                }
            }
            Err(_) => {}
        }
    }
    job.progress.set_engine("recorrido paralelo");
    job.progress.files.store(0, Ordering::Relaxed);
    job.progress.dirs.store(0, Ordering::Relaxed);
    job.progress.bytes.store(0, Ordering::Relaxed);
    Ok(from_walk(root, job))
}

pub fn view(t: &Tree, path: Option<&str>, prot: &Protector) -> Option<Value> {
    let idx = match path {
        Some(p) if !p.is_empty() => *t.index.get(&key(p))?,
        _ => t.root,
    };
    let n = &t.nodes[idx];
    let mut children: Vec<Value> = n.children.iter().map(|&c| {
        let cn = &t.nodes[c];
        json!({"path": cn.path, "name": cn.name, "size": cn.size, "local": cn.local, "cloud": cn.cloud,
               "files": cn.files, "has_children": !cn.children.is_empty(), "protected": prot.reason(&cn.path)})
    }).collect();
    children.sort_by(|a, b| b["size"].as_u64().cmp(&a["size"].as_u64()));
    let sep = if n.path.ends_with('\\') { "" } else { "\\" };
    let top: Vec<Value> = n.top.iter().map(|f| {
        let fp = format!("{}{}{}", n.path, sep, f.name);
        json!({"name": f.name, "size": f.size, "cloud": f.cloud, "mtime": f.mtime, "path": fp, "protected": prot.reason(&fp)})
    }).collect();
    let mut crumbs = vec![];
    let mut cur = Some(idx);
    while let Some(i) = cur {
        crumbs.push(json!({"path": t.nodes[i].path, "name": t.nodes[i].name}));
        cur = t.nodes[i].parent;
    }
    crumbs.reverse();
    Some(json!({
        "path": n.path, "name": n.name, "size": n.size, "local": n.local, "cloud": n.cloud, "files": n.files,
        "own_files": n.own_files, "own_size": n.own_size, "children": children, "top": top, "crumbs": crumbs,
        "root": t.nodes[t.root].path, "protected": prot.reason(&n.path), "engine": t.engine,
    }))
}
