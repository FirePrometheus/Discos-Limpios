//! Llamadas directas a la API de Windows (sin dependencias extra).
use std::ffi::c_void;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;

#[link(name = "kernel32")]
extern "system" {
    fn GetLogicalDrives() -> u32;
    fn GetDriveTypeW(root: *const u16) -> u32;
    fn GetVolumeInformationW(
        root: *const u16, name: *mut u16, name_len: u32, serial: *mut u32,
        max_comp: *mut u32, flags: *mut u32, fs_name: *mut u16, fs_len: u32,
    ) -> i32;
    fn GetDiskFreeSpaceExW(dir: *const u16, avail: *mut u64, total: *mut u64, free: *mut u64) -> i32;
    fn GetFileAttributesW(path: *const u16) -> u32;
    fn CreateFileW(name: *const u16, access: u32, share: u32, sa: *mut c_void, disp: u32, flags: u32, tmpl: isize) -> isize;
    fn DeviceIoControl(dev: isize, code: u32, inb: *const c_void, insz: u32, outb: *mut c_void, outsz: u32, ret: *mut u32, ov: *mut c_void) -> i32;
    fn CloseHandle(h: isize) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    fn SHFileOperationW(op: *mut ShFileOpW) -> i32;
    fn SHQueryRecycleBinW(root: *const u16, info: *mut ShQueryRbInfo) -> i32;
}

#[link(name = "ole32")]
extern "system" {
    fn CoInitializeEx(reserved: *mut c_void, coinit: u32) -> i32;
}

#[repr(C)]
struct ShFileOpW {
    hwnd: isize,
    w_func: u32,
    p_from: *const u16,
    p_to: *const u16,
    f_flags: u16,
    f_any_operations_aborted: i32,
    h_name_mappings: *mut c_void,
    lpsz_progress_title: *const u16,
}

#[repr(C)]
struct ShQueryRbInfo {
    cb_size: u32,
    i64_size: i64,
    i64_num_items: i64,
}

pub const ATTR_OFFLINE: u32 = 0x1000;
pub const ATTR_RECALL_ON_OPEN: u32 = 0x40000;
pub const ATTR_RECALL_ON_DATA_ACCESS: u32 = 0x400000;
pub const CLOUD_MASK: u32 = ATTR_OFFLINE | ATTR_RECALL_ON_OPEN | ATTR_RECALL_ON_DATA_ACCESS;

pub fn wide(s: &str) -> Vec<u16> {
    std::ffi::OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

fn from_wide(buf: &[u16]) -> String {
    let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..n])
}

#[derive(serde::Serialize, Clone)]
pub struct Drive {
    pub root: String,
    pub label: String,
    pub fs: String,
    pub total: u64,
    pub used: u64,
    pub free: u64,
    pub removable: bool,
}

pub fn list_drives() -> Vec<Drive> {
    let mut out = Vec::new();
    let mask = unsafe { GetLogicalDrives() };
    for i in 0..26u32 {
        if (mask >> i) & 1 == 0 {
            continue;
        }
        let letter = (b'A' + i as u8) as char;
        let root = format!("{}:\\", letter);
        let w = wide(&root);
        let dtype = unsafe { GetDriveTypeW(w.as_ptr()) };
        if dtype != 2 && dtype != 3 {
            continue; // solo extraíbles y fijos
        }
        let mut name = [0u16; 261];
        let mut fs = [0u16; 261];
        unsafe {
            GetVolumeInformationW(w.as_ptr(), name.as_mut_ptr(), 261, std::ptr::null_mut(),
                std::ptr::null_mut(), std::ptr::null_mut(), fs.as_mut_ptr(), 261);
        }
        let (mut avail, mut total, mut free) = (0u64, 0u64, 0u64);
        let ok = unsafe { GetDiskFreeSpaceExW(w.as_ptr(), &mut avail, &mut total, &mut free) };
        if ok == 0 || total == 0 {
            continue;
        }
        out.push(Drive {
            root, label: from_wide(&name), fs: from_wide(&fs), total,
            used: total.saturating_sub(free), free, removable: dtype == 2,
        });
    }
    out
}

pub fn file_attributes(path: &str) -> u32 {
    let w = wide(path);
    unsafe { GetFileAttributesW(w.as_ptr()) }
}

pub fn is_cloud_attr(attrs: u32) -> bool {
    attrs != u32::MAX && attrs & CLOUD_MASK != 0
}

pub fn recycle_bin_size(root: &str) -> u64 {
    let w = wide(root);
    let mut info = ShQueryRbInfo { cb_size: std::mem::size_of::<ShQueryRbInfo>() as u32, i64_size: 0, i64_num_items: 0 };
    let r = unsafe { SHQueryRecycleBinW(w.as_ptr(), &mut info) };
    if r == 0 { info.i64_size.max(0) as u64 } else { 0 }
}

#[derive(serde::Serialize)]
pub struct TrashResult {
    pub ok: bool,
    pub count: usize,
    pub errors: Vec<String>,
}

/// Envía a la Papelera. Con FOF_WANTNUKEWARNING, Windows avisa si algo no cabe y se borraría para siempre.
pub fn send_to_recycle_bin(paths: &[String]) -> TrashResult {
    const FO_DELETE: u32 = 3;
    const FOF_SILENT: u16 = 0x4;
    const FOF_NOCONFIRMATION: u16 = 0x10;
    const FOF_ALLOWUNDO: u16 = 0x40;
    const FOF_NOERRORUI: u16 = 0x400;
    const FOF_WANTNUKEWARNING: u16 = 0x4000;
    unsafe { CoInitializeEx(std::ptr::null_mut(), 0x2) };
    let mut done = 0;
    let mut errors = Vec::new();
    for (i, chunk) in paths.chunks(200).enumerate() {
        let mut from: Vec<u16> = Vec::new();
        for p in chunk {
            let abs = Path::new(p);
            from.extend(abs.as_os_str().encode_wide());
            from.push(0);
        }
        from.push(0); // doble nulo final
        let mut op = ShFileOpW {
            hwnd: 0, w_func: FO_DELETE, p_from: from.as_ptr(), p_to: std::ptr::null(),
            f_flags: FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI | FOF_WANTNUKEWARNING,
            f_any_operations_aborted: 0, h_name_mappings: std::ptr::null_mut(), lpsz_progress_title: std::ptr::null(),
        };
        let r = unsafe { SHFileOperationW(&mut op) };
        if r != 0 {
            errors.push(format!("código {} en lote {}", r, i + 1));
        } else if op.f_any_operations_aborted != 0 {
            errors.push(format!("operación cancelada en lote {}", i + 1));
        } else {
            done += chunk.len();
        }
    }
    TrashResult { ok: errors.is_empty(), count: done, errors }
}

/// FILETIME (100 ns desde 1601) a segundos Unix.
pub fn filetime_to_unix(ft: u64) -> f64 {
    if ft == 0 { return 0.0; }
    (ft as f64 - 116_444_736_000_000_000.0) / 10_000_000.0
}

/// ¿La unidad es un disco mecánico (con penalización por búsqueda)? None si no se pudo saber.
pub fn drive_is_hdd(letter: char) -> Option<bool> {
    #[repr(C)]
    struct Query { property_id: u32, query_type: u32, extra: [u8; 4] }
    #[repr(C)]
    struct SeekPenalty { version: u32, size: u32, incurs_seek_penalty: u8, _pad: [u8; 3] }
    const IOCTL_STORAGE_QUERY_PROPERTY: u32 = 0x002D_1400;
    let dev = wide(&format!("\\\\.\\{}:", letter));
    let h = unsafe { CreateFileW(dev.as_ptr(), 0, 0x1 | 0x2, std::ptr::null_mut(), 3, 0, 0) };
    if h == -1 || h == 0 {
        return None;
    }
    let q = Query { property_id: 7, query_type: 0, extra: [0; 4] }; // StorageDeviceSeekPenaltyProperty
    let mut out = SeekPenalty { version: 0, size: 0, incurs_seek_penalty: 0, _pad: [0; 3] };
    let mut ret = 0u32;
    let ok = unsafe {
        DeviceIoControl(h, IOCTL_STORAGE_QUERY_PROPERTY, &q as *const _ as *const c_void, std::mem::size_of::<Query>() as u32,
            &mut out as *mut _ as *mut c_void, std::mem::size_of::<SeekPenalty>() as u32, &mut ret, std::ptr::null_mut())
    };
    unsafe { CloseHandle(h) };
    if ok == 0 { None } else { Some(out.incurs_seek_penalty != 0) }
}
