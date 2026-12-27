//! Windows handles are acquired, validated and released on the same thread.
use crate::*;
use std::{
    collections::{HashMap, HashSet},
    mem::size_of,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::*,
    System::{Performance::*, Power::*, ProcessStatus::*, Threading::*},
    UI::WindowsAndMessaging::*,
};
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn ticks(t: FILETIME) -> u64 {
    (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64
}
pub fn times() -> Option<(u64, u64)> {
    // SAFETY: all outputs are writable FILETIMEs.
    unsafe {
        let mut t = [FILETIME::default(); 3];
        (GetSystemTimes(&mut t[0], &mut t[1], &mut t[2]) != 0)
            .then(|| (ticks(t[0]), ticks(t[1]) + ticks(t[2])))
    }
}
pub fn system(s: &mut Sample) {
    // SAFETY: structures are ABI-sized and outputs read only on success.
    unsafe {
        let mut p = PERFORMANCE_INFORMATION::default();
        if GetPerformanceInfo(&mut p, size_of::<PERFORMANCE_INFORMATION>() as u32) != 0 {
            s.threads = p.ThreadCount;
            s.handles = p.HandleCount;
            s.commit = (p.CommitTotal * p.PageSize) as u64;
            s.cache = (p.SystemCache * p.PageSize) as u64;
            s.paged = (p.KernelPaged * p.PageSize) as u64;
            s.nonpaged = (p.KernelNonpaged * p.PageSize) as u64;
        }
        let mut b = SYSTEM_POWER_STATUS::default();
        if GetSystemPowerStatus(&mut b) != 0 && b.BatteryFlag != 255 && b.BatteryFlag & 128 == 0 {
            s.charge = (b.BatteryLifePercent <= 100).then_some(b.BatteryLifePercent);
            s.plugged = (b.ACLineStatus <= 1).then_some(b.ACLineStatus == 1);
            s.remaining = (b.BatteryLifeTime != u32::MAX).then_some(b.BatteryLifeTime)
        }
        GetWindowThreadProcessId(GetForegroundWindow(), &mut s.foreground);
    }
}
pub fn windows() -> (HashSet<u32>, HashSet<u32>) {
    type Sets = (HashSet<u32>, HashSet<u32>);
    unsafe extern "system" fn visit(h: HWND, arg: LPARAM) -> i32 {
        // SAFETY: EnumWindows calls synchronously while the Sets value is exclusively borrowed.
        unsafe {
            if IsWindowVisible(h) != 0
                && GetWindow(h, GW_OWNER).is_null()
                && GetWindowTextLengthW(h) > 0
            {
                let data = &mut *(arg as *mut Sets);
                let mut pid = 0;
                GetWindowThreadProcessId(h, &mut pid);
                data.0.insert(pid);
                if IsHungAppWindow(h) != 0 {
                    data.1.insert(pid);
                }
            }
        }
        1
    }
    let mut out = Sets::default();
    // SAFETY: see visit above.
    unsafe {
        EnumWindows(Some(visit), &mut out as *mut Sets as isize);
    }
    out
}
pub fn reduced() -> bool {
    let mut yes = 1i32;
    // SAFETY: SPI_GETCLIENTAREAANIMATION expects a BOOL output.
    unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            (&mut yes as *mut i32).cast(),
            0,
        ) != 0
            && yes == 0
    }
}
struct Owned(HANDLE);
impl Drop for Owned {
    fn drop(&mut self) {
        // SAFETY: Owned has unique ownership of this valid process handle.
        unsafe {
            CloseHandle(self.0);
        }
    }
}
fn open(pid: u32, rights: u32) -> Option<(Owned, u64)> {
    // SAFETY: handle lifetime is bound to Owned and time buffers are initialized.
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | rights, 0, pid);
        if h.is_null() {
            return None;
        }
        let owner = Owned(h);
        let mut t = [FILETIME::default(); 4];
        if GetProcessTimes(h, &mut t[0], &mut t[1], &mut t[2], &mut t[3]) == 0 {
            return None;
        }
        Some((owner, ticks(t[0])))
    }
}
pub fn creation(pid: u32) -> Option<u64> {
    open(pid, 0).map(|r| r.1)
}
pub fn details(key: Key) -> Option<String> {
    let (h, t) = open(key.0, 0)?;
    if t != key.1 {
        return None;
    }
    // SAFETY: h remains open through the queries.
    unsafe {
        let (mut n, mut proc, mut native) = (0, 0, 0);
        if GetProcessHandleCount(h.0, &mut n) == 0
            || IsWow64Process2(h.0, &mut proc, &mut native) == 0
        {
            return None;
        }
        let arch = match if proc == 0 { native } else { proc } {
            0x8664 => "x64",
            0xaa64 => "ARM64",
            0x14c => "x86",
            _ => "Other",
        };
        let priority = match GetPriorityClass(h.0) {
            NORMAL_PRIORITY_CLASS => "Normal",
            BELOW_NORMAL_PRIORITY_CLASS => "Below normal",
            IDLE_PRIORITY_CLASS => "Low",
            HIGH_PRIORITY_CLASS => "High",
            ABOVE_NORMAL_PRIORITY_CLASS => "Above normal",
            _ => "Other",
        };
        Some(format!("{arch}    /    {n} handles    /    {priority}"))
    }
}
#[derive(Clone, Copy, Debug)]
pub enum Action {
    End,
    Lower,
    Normal,
}
pub fn change(key: Key, action: Action) -> Result<(), String> {
    let pid = key.0;
    if pid <= 4 || pid == std::process::id() || key.1 == 0 {
        return Err("Protected process".into());
    }
    let rights = match action {
        Action::End => PROCESS_TERMINATE,
        _ => PROCESS_SET_INFORMATION,
    };
    let (h, t) = open(pid, rights).ok_or("Access denied or process exited")?;
    if t != key.1 {
        return Err("Process identity changed".into());
    }
    // SAFETY: query and act on the very same handle. Fail closed on missing identity or critical flag.
    unsafe {
        let mut critical = 1;
        let mut buf = [0u16; 32768];
        let mut len = buf.len() as u32;
        if IsProcessCritical(h.0, &mut critical) == 0
            || critical != 0
            || QueryFullProcessImageNameW(h.0, 0, buf.as_mut_ptr(), &mut len) == 0
        {
            return Err("Cannot verify safety".into());
        }
        let path = String::from_utf16_lossy(&buf[..len as usize]).to_lowercase();
        let root = std::env::var("SystemRoot")
            .map_err(|_| "Missing Windows directory")?
            .to_lowercase();
        if path.starts_with(&root)
            || path.contains("\\windows\\")
            || path.contains("defender")
            || path.contains("securityhealth")
            || path.contains("antimalware")
            || path.contains("msmpeng")
            || !windows().0.contains(&pid)
        {
            return Err("Only non-system windowed applications are eligible".into());
        }
        let ok = match action {
            Action::End => TerminateProcess(h.0, 1),
            Action::Lower => SetPriorityClass(h.0, BELOW_NORMAL_PRIORITY_CLASS),
            Action::Normal => SetPriorityClass(h.0, NORMAL_PRIORITY_CLASS),
        };
        if ok == 0 {
            return Err(std::io::Error::last_os_error().to_string());
        }
        Ok(())
    }
}
pub struct Counters {
    q: PDH_HQUERY,
    items: [PDH_HCOUNTER; 5],
}
impl Drop for Counters {
    fn drop(&mut self) {
        // SAFETY: a query owns its counters.
        unsafe {
            if !self.q.is_null() {
                PdhCloseQuery(self.q);
            }
        }
    }
}
impl Counters {
    pub fn start() -> Self {
        let mut c = Self {
            q: null_mut(),
            items: [null_mut(); 5],
        };
        // SAFETY: PDH copies the NUL-terminated paths, failures leave counters disabled.
        unsafe {
            if PdhOpenQueryW(null(), 0, &mut c.q) == 0 {
                for (ptr, path) in c.items.iter_mut().zip([
                    r"\PhysicalDisk(_Total)\% Idle Time",
                    r"\PhysicalDisk(_Total)\Disk Read Bytes/sec",
                    r"\PhysicalDisk(_Total)\Disk Write Bytes/sec",
                    r"\GPU Engine(*)\Utilization Percentage",
                    r"\GPU Adapter Memory(*)\Dedicated Usage",
                ]) {
                    if PdhAddEnglishCounterW(c.q, wide(path).as_ptr(), 0, ptr) != 0 {
                        *ptr = null_mut()
                    }
                }
                PdhCollectQueryData(c.q);
            }
        }
        c
    }
    fn array(&self, i: usize) -> Vec<(String, f32)> {
        let h = self.items[i];
        if h.is_null() {
            return vec![];
        }
        let (mut size, mut count) = (0, 0);
        // SAFETY: PDH reports bytes including strings. Allocate an aligned buffer, verify status and count before reading.
        unsafe {
            if PdhGetFormattedCounterArrayW(h, PDH_FMT_DOUBLE, &mut size, &mut count, null_mut())
                != PDH_MORE_DATA
                || size > 16_777_216
            {
                return vec![];
            }
            let cap = (size as usize).div_ceil(size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>());
            let mut buf = vec![PDH_FMT_COUNTERVALUE_ITEM_W::default(); cap];
            if PdhGetFormattedCounterArrayW(
                h,
                PDH_FMT_DOUBLE,
                &mut size,
                &mut count,
                buf.as_mut_ptr(),
            ) != 0
                || count as usize > cap
            {
                return vec![];
            }
            buf[..count as usize]
                .iter()
                .filter_map(|item| {
                    let v = item.FmtValue.Anonymous.doubleValue;
                    if item.FmtValue.CStatus > 1 || !v.is_finite() || item.szName.is_null() {
                        return None;
                    }
                    let n = windows_sys::Win32::Globalization::lstrlenW(item.szName);
                    Some((
                        String::from_utf16_lossy(std::slice::from_raw_parts(
                            item.szName,
                            n as usize,
                        )),
                        v.max(0.) as f32,
                    ))
                })
                .collect()
        }
    }
    pub fn read(&self, s: &mut Sample) -> HashMap<u32, f32> {
        let mut per = HashMap::<u32, f32>::new();
        // SAFETY: query is owned and read on the collector thread only.
        if self.q.is_null() || unsafe { PdhCollectQueryData(self.q) } != 0 {
            return per;
        }
        let one = |i| self.array(i).first().map(|x| x.1);
        s.disk = one(0).map(|v| (100. - v).clamp(0., 100.));
        s.read = one(1).map(|x| x as u64);
        s.write = one(2).map(|x| x as u64);
        let mut engines = HashMap::<String, f32>::new();
        for (name, v) in self.array(3) {
            if let Some((pid, engine)) = name.strip_prefix("pid_").and_then(|n| n.split_once('_'))
                && let Ok(pid) = pid.parse::<u32>()
            {
                *engines.entry(engine.to_string()).or_default() += v;
                let slot = per.entry(pid).or_default();
                *slot = slot.max(v.min(100.));
            }
        }
        s.gpu = engines
            .values()
            .copied()
            .reduce(f32::max)
            .map(|v| v.min(100.));
        s.vram = self
            .array(4)
            .iter()
            .map(|(_, v)| *v as u64)
            .reduce(u64::saturating_add);
        per
    }
}
