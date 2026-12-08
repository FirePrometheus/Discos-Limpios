//! Reglas de protección: lo protegido nunca se puede enviar a la papelera.
use crate::config::Config;
use regex::Regex;

pub struct Protector {
    paths: Vec<String>,
    sys_paths: Vec<String>,
    kw_re: Option<Regex>,
    exts: Vec<String>,
    home: String,
}

pub fn expand_env(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(a) = rest.find('%') {
        out.push_str(&rest[..a]);
        let after = &rest[a + 1..];
        if let Some(b) = after.find('%') {
            let name = &after[..b];
            match std::env::var(name) {
                Ok(v) if !name.is_empty() => out.push_str(&v),
                _ => { out.push('%'); out.push_str(name); out.push('%'); }
            }
            rest = &after[b + 1..];
        } else {
            out.push('%');
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

/// Normaliza: variables de entorno, separadores, minúsculas, sin barra final (salvo raíz).
pub fn norm(p: &str) -> String {
    let mut s = expand_env(p.trim()).replace('/', "\\").to_lowercase();
    while s.len() > 3 && s.ends_with('\\') {
        s.pop();
    }
    s
}

/// Comodines * y ? (sin distinguir mayúsculas; ya viene normalizado).
fn wild(pat: &[char], txt: &[char]) -> bool {
    let (mut p, mut t, mut star, mut mark) = (0usize, 0usize, None::<usize>, 0usize);
    while t < txt.len() {
        if p < pat.len() && (pat[p] == '?' || pat[p] == txt[t]) {
            p += 1;
            t += 1;
        } else if p < pat.len() && pat[p] == '*' {
            star = Some(p);
            mark = t;
            p += 1;
        } else if let Some(s) = star {
            p = s + 1;
            mark += 1;
            t = mark;
        } else {
            return false;
        }
    }
    while p < pat.len() && pat[p] == '*' {
        p += 1;
    }
    p == pat.len()
}

fn under(path: &str, pattern: &str) -> bool {
    let t: Vec<char> = path.chars().collect();
    let p: Vec<char> = pattern.chars().collect();
    if wild(&p, &t) {
        return true;
    }
    let mut p2 = p.clone();
    p2.extend("\\*".chars());
    wild(&p2, &t)
}

impl Protector {
    pub fn new(cfg: &Config) -> Self {
        let env = |k: &str, d: &str| std::env::var(k).unwrap_or_else(|_| d.to_string());
        let sys = vec![
            env("SystemRoot", "C:\\Windows"),
            env("ProgramFiles", "C:\\Program Files"),
            env("ProgramFiles(x86)", "C:\\Program Files (x86)"),
            env("ProgramData", "C:\\ProgramData"),
            "*\\System Volume Information".into(),
            "*\\$Recycle.Bin".into(),
            "?:\\Recovery".into(),
        ];
        let kws: Vec<String> = cfg.protected_keywords.iter().map(|k| k.trim().to_lowercase())
            .filter(|k| !k.is_empty()).collect();
        let kw_re = if kws.is_empty() {
            None
        } else {
            let alt = kws.iter().map(|k| regex::escape(k)).collect::<Vec<_>>().join("|");
            // palabra completa: no coincide "art" dentro de "partida"
            Regex::new(&format!(r"(?i)(?:^|[^\p{{L}}\p{{N}}])({})(?:$|[^\p{{L}}\p{{N}}])", alt)).ok()
        };
        let exts = cfg.protected_extensions.iter().map(|e| {
            let e = e.trim().to_lowercase();
            if e.starts_with('.') { e } else { format!(".{}", e) }
        }).filter(|e| e.len() > 1).collect();
        Protector {
            paths: cfg.protected_paths.iter().filter(|p| !p.trim().is_empty()).map(|p| norm(p)).collect(),
            sys_paths: sys.iter().map(|p| norm(p)).collect(),
            kw_re,
            exts,
            home: norm(&env("USERPROFILE", "C:\\Users")),
        }
    }

    /// Motivo de protección, o None si se puede enviar a la papelera.
    pub fn reason(&self, path: &str) -> Option<String> {
        let p = norm(path);
        if p.len() <= 3 {
            return Some("raíz de unidad".into());
        }
        if p == self.home {
            return Some("carpeta de usuario".into());
        }
        if self.sys_paths.iter().any(|s| under(&p, s)) {
            return Some("carpeta del sistema".into());
        }
        if self.paths.iter().any(|s| under(&p, s)) {
            return Some("ruta protegida".into());
        }
        let name = p.rsplit('\\').next().unwrap_or("");
        if let Some(dot) = name.rfind('.') {
            let ext = &name[dot..];
            if self.exts.iter().any(|e| e == ext) {
                return Some(format!("tipo de archivo protegido ({})", ext));
            }
        }
        if let Some(re) = &self.kw_re {
            if let Some(c) = re.captures(path) {
                return Some(format!("palabra protegida: {}", &c[1]));
            }
        }
        None
    }
}
