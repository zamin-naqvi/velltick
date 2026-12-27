//! Optional local metadata. CompanyName comes from an editable version resource.
use super::*;
use native::wide;
use std::{collections::HashMap, ptr::null_mut, sync::Mutex};
use windows_sys::Win32::{Security::WinTrust::*, Storage::FileSystem::*};
#[derive(Clone, Default)]
struct Description {
    company: String,
    version: String,
    signature: String,
}
fn describe(path: &str) -> Description {
    let path = wide(path);
    let mut d = Description::default();
    // SAFETY: the UTF-16 path and both input structures outlive verification.
    // Cache-only policy prevents network retrieval. No verification state is retained.
    unsafe {
        let mut file = WINTRUST_FILE_INFO {
            cbStruct: size_of::<WINTRUST_FILE_INFO>() as u32,
            pcwszFilePath: path.as_ptr(),
            ..Default::default()
        };
        let mut data = WINTRUST_DATA {
            cbStruct: size_of::<WINTRUST_DATA>() as u32,
            dwUIChoice: WTD_UI_NONE,
            fdwRevocationChecks: WTD_REVOKE_NONE,
            dwUnionChoice: WTD_CHOICE_FILE,
            Anonymous: WINTRUST_DATA_0 { pFile: &mut file },
            dwStateAction: WTD_STATEACTION_IGNORE,
            dwProvFlags: WTD_CACHE_ONLY_URL_RETRIEVAL,
            ..Default::default()
        };
        let mut policy = WINTRUST_ACTION_GENERIC_VERIFY_V2;
        let status = WinVerifyTrust(
            null_mut(),
            &mut policy,
            (&mut data as *mut WINTRUST_DATA).cast(),
        );
        d.signature = if status == 0 {
            "Passed offline policy".into()
        } else {
            format!("Unverified ({:08X})", status as u32)
        };
        let size = GetFileVersionInfoSizeW(path.as_ptr(), null_mut());
        if size == 0 || size > 4 * 1024 * 1024 {
            return d;
        }
        let mut data = vec![0u32; (size as usize).div_ceil(4)];
        if GetFileVersionInfoW(path.as_ptr(), 0, size, data.as_mut_ptr().cast()) == 0 {
            return d;
        }
        // VerQueryValueW returns pointers inside the supplied version block. Check
        // returned ranges before reading, including for malformed resources.
        let query = |key: &str| -> Option<&[u16]> {
            let mut ptr = null_mut();
            let mut len = 0;
            if VerQueryValueW(data.as_ptr().cast(), wide(key).as_ptr(), &mut ptr, &mut len) == 0
                || ptr.is_null()
            {
                return None;
            }
            let n = if key.starts_with(r"\Var") {
                len as usize / 2
            } else {
                len as usize
            };
            let start = ptr as usize;
            if !start.is_multiple_of(2)
                || start < data.as_ptr() as usize
                || start.checked_add(n * 2)? > data.as_ptr() as usize + size as usize
            {
                return None;
            }
            Some(std::slice::from_raw_parts(ptr.cast(), n))
        };
        if let Some(t) = query(r"\VarFileInfo\Translation")
            && t.len() >= 2
        {
            let read = |key: &str| {
                query(&format!(
                    r"\StringFileInfo\{:04x}{:04x}\{}",
                    t[0], t[1], key
                ))
                .map(|v| {
                    String::from_utf16_lossy(v)
                        .trim_matches('\0')
                        .chars()
                        .take(80)
                        .collect()
                })
                .unwrap_or_default()
            };
            d.company = read("CompanyName");
            d.version = read("FileVersion");
        }
    }
    d
}
type Lookup = Arc<Mutex<HashMap<velltick_engine::Key, Option<Description>>>>;
#[derive(Default)]
pub struct Metadata(Lookup);
impl Metadata {
    pub fn show(&self, ui: &mut Ui, p: &Process) {
        if p.path.is_empty() || p.path.starts_with("\\\\") || p.id.1 == 0 {
            return;
        }
        let mut map = self.0.lock().unwrap();
        if map.len() >= 128 {
            map.clear()
        }
        let data = map.entry(p.id).or_insert_with(|| {
            let cache = self.0.clone();
            let path = p.path.clone();
            let id = p.id;
            let ctx = ui.ctx().clone();
            std::thread::spawn(move || {
                let d = describe(&path);
                cache.lock().unwrap().insert(id, Some(d));
                ctx.request_repaint();
            });
            None
        });
        if let Some(d) = data {
            if !d.company.is_empty() {
                ui.label(hint(format!(
                    "File metadata · {}   {}",
                    d.company, d.version
                )));
            }
            ui.label(hint(format!("Signature · {}",d.signature))).on_hover_text("Checks the current file on disk. Offline verification can miss catalog signatures and revocations. A signature alone does not establish safety.");
        } else {
            ui.label(hint("Reading local file metadata…"));
        }
    }
}
#[test]
fn metadata_query() {
    let path = std::env::var("WINDIR").unwrap() + r"\System32\kernel32.dll";
    let d = describe(&path);
    assert!(!d.signature.is_empty());
    assert!(!d.version.is_empty())
}
