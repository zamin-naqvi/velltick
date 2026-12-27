use super::*;
use native::wide;
use std::{
    ptr::{null, null_mut},
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::{LibraryLoader::GetModuleHandleW, Registry::*},
    UI::{Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
};
pub fn properties(file: &str) {
    let path = wide(file);
    std::thread::spawn(move || {
        // SAFETY: path remains NUL-terminated and alive until the dialog closes.
        unsafe {
            SHObjectProperties(null_mut(), SHOP_FILEPATH as u32, path.as_ptr(), null());
        }
    });
}
pub fn registry() -> Vec<(String, String)> {
    let mut entries = vec![];
    // SAFETY: query values by name only. No command strings are read or interpreted.
    unsafe {
        for (root, scope) in [(HKEY_CURRENT_USER, "User"), (HKEY_LOCAL_MACHINE, "Machine")] {
            let mut key = null_mut();
            if RegOpenKeyExW(
                root,
                wide(r"Software\Microsoft\Windows\CurrentVersion\Run").as_ptr(),
                0,
                KEY_READ,
                &mut key,
            ) != 0
            {
                continue;
            }
            for index in 0..4096 {
                let mut buf = [0u16; 16384];
                let mut n = buf.len() as u32;
                if RegEnumValueW(
                    key,
                    index,
                    buf.as_mut_ptr(),
                    &mut n,
                    null(),
                    null_mut(),
                    null_mut(),
                    null_mut(),
                ) != 0
                {
                    break;
                }
                entries.push((
                    String::from_utf16_lossy(&buf[..n as usize]),
                    scope.to_owned(),
                ));
            }
            RegCloseKey(key);
        }
    }
    entries.sort();
    entries
}
pub fn image(path: &str) -> Option<ColorImage> {
    if path.is_empty() || path.starts_with("\\\\") {
        return None;
    }
    // SAFETY: the owned icon and DIB are drawn into a private memory DC and released in reverse order.
    unsafe {
        let mut info = SHFILEINFOW::default();
        if SHGetFileInfoW(
            wide(path).as_ptr(),
            0,
            &mut info,
            size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_LARGEICON,
        ) == 0
        {
            return None;
        }
        let dc = CreateCompatibleDC(null_mut());
        if dc.is_null() {
            DestroyIcon(info.hIcon);
            return None;
        }
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: 32,
                biHeight: -32,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut pixels = null_mut();
        let bm = CreateDIBSection(dc, &bmi, DIB_RGB_COLORS, &mut pixels, null_mut(), 0);
        let mut result = None;
        if !bm.is_null() && !pixels.is_null() {
            let previous = SelectObject(dc, bm);
            if !previous.is_null() {
                std::ptr::write_bytes(pixels, 0, 4096);
                if DrawIconEx(dc, 0, 0, info.hIcon, 32, 32, 0, null_mut(), DI_NORMAL) != 0 {
                    GdiFlush();
                    let buf = std::slice::from_raw_parts_mut(pixels as *mut u8, 4096);
                    for px in buf.as_chunks_mut::<4>().0 {
                        px.swap(0, 2);
                    }
                    if buf.as_chunks::<4>().0.iter().any(|px| px[3] > 0) {
                        result = Some(ColorImage::from_rgba_premultiplied([32, 32], buf));
                    }
                }
                SelectObject(dc, previous);
            }
            DeleteObject(bm);
        }
        DeleteDC(dc);
        DestroyIcon(info.hIcon);
        result
    }
}
pub fn start(ctx: Context, state: Arc<Mutex<Shared>>, quit: Arc<AtomicBool>) {
    std::thread::spawn(move || {
        // SAFETY: message-only window, icon, menu and shortcut all belong to this thread.
        unsafe {
            let module = GetModuleHandleW(null());
            let h = CreateWindowExW(
                0,
                wide("STATIC").as_ptr(),
                null(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                null_mut(),
                module,
                null(),
            );
            let icon = LoadImageW(
                module,
                std::ptr::without_provenance(1),
                IMAGE_ICON,
                16,
                16,
                LR_SHARED,
            );
            let mut data = NOTIFYICONDATAW {
                cbSize: size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: h,
                uID: 1,
                uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
                uCallbackMessage: WM_APP + 7,
                hIcon: icon,
                ..Default::default()
            };
            let mut last = 0;
            let mut key = 0;
            let mut shown = false;
            while !quit.load(Ordering::Relaxed) {
                let (next, sample) = {
                    let shared = state.lock().unwrap();
                    (shared.prefs.hotkey, shared.rec.ring.back().cloned())
                };
                if next != key {
                    UnregisterHotKey(null_mut(), 10);
                    key = next;
                    if RegisterHotKey(null_mut(), 10, MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT, key)
                        == 0
                    {
                        state.lock().unwrap().message =
                            "Global shortcut unavailable. Choose another letter in Settings."
                                .into();
                        ctx.request_repaint();
                    }
                }
                if !h.is_null()
                    && !icon.is_null()
                    && let Some(s) = sample
                    && s.at != last
                {
                    last = s.at;
                    let text = format!(
                        "Velltick   ·   CPU {}   ·   RAM {}",
                        value(0, s.cpu),
                        value(1, s.metric(1))
                    );
                    data.szTip = [0; 128];
                    for (dst, src) in data.szTip.iter_mut().zip(text.encode_utf16().take(127)) {
                        *dst = src
                    }
                    let ok =
                        Shell_NotifyIconW(if shown { NIM_MODIFY } else { NIM_ADD }, &data) != 0;
                    if shown && !ok {
                        ctx.send_viewport_cmd(ViewportCommand::Visible(true))
                    }
                    shown = ok;
                    state.lock().unwrap().ready = ok;
                }
                let mut msg = MSG::default();
                while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                    let mut cmd = None;
                    if msg.message == WM_HOTKEY {
                        cmd = Some(22)
                    } else if msg.message == WM_APP + 7 {
                        match msg.lParam as u32 {
                            WM_LBUTTONUP => cmd = Some(0),
                            WM_RBUTTONUP => {
                                let menu = CreatePopupMenu();
                                if !menu.is_null() {
                                    for (id, text) in [
                                        (1, "Open Velltick"),
                                        (22, "Find process"),
                                        (21, "Mini monitor"),
                                        (23, "Capture incident"),
                                        (15, "Settings"),
                                        (24, "Quit"),
                                    ] {
                                        AppendMenuW(menu, MF_STRING, id, wide(text).as_ptr());
                                    }
                                    let mut pt = POINT::default();
                                    GetCursorPos(&mut pt);
                                    SetForegroundWindow(h);
                                    let id = TrackPopupMenu(
                                        menu,
                                        TPM_RETURNCMD | TPM_RIGHTBUTTON,
                                        pt.x,
                                        pt.y,
                                        0,
                                        h,
                                        null(),
                                    );
                                    DestroyMenu(menu);
                                    if id > 0 {
                                        cmd = Some(id as usize - 1)
                                    }
                                }
                            }
                            _ => {}
                        }
                    } else {
                        TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }
                    if let Some(c) = cmd {
                        if c != 22 && c != 20 {
                            ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                            ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
                            ctx.send_viewport_cmd(ViewportCommand::Focus)
                        }
                        if c == 22 {
                            state.lock().unwrap().rec.trigger(now())
                        } else {
                            state.lock().unwrap().command = Some(c)
                        }
                        ctx.request_repaint();
                    }
                }
                std::thread::sleep(std::time::Duration::from_millis(110));
            }
            if shown {
                Shell_NotifyIconW(NIM_DELETE, &data);
            }
            UnregisterHotKey(null_mut(), 10);
            if !h.is_null() {
                DestroyWindow(h);
            }
        }
    });
}

pub fn services() -> Vec<(String, u32, bool)> {
    use windows_sys::Win32::System::Services::*;
    let mut rows = vec![];
    // SAFETY: request enumeration only. Keep the aligned buffer alive while copying each name.
    unsafe {
        let scm = OpenSCManagerW(null(), null(), SC_MANAGER_ENUMERATE_SERVICE);
        if scm.is_null() {
            return rows;
        }
        let mut resume = 0;
        let mut buf = vec![0u64; 32768];
        loop {
            let (mut bytes, mut count) = (0, 0);
            let ok = EnumServicesStatusExW(
                scm,
                SC_ENUM_PROCESS_INFO,
                SERVICE_WIN32,
                SERVICE_STATE_ALL,
                buf.as_mut_ptr().cast(),
                (buf.len() * 8) as u32,
                &mut bytes,
                &mut count,
                &mut resume,
                null(),
            );
            if ok == 0 && GetLastError() != ERROR_MORE_DATA {
                break;
            }
            if count == 0
                || count as usize > buf.len() * 8 / size_of::<ENUM_SERVICE_STATUS_PROCESSW>()
            {
                break;
            }
            for item in std::slice::from_raw_parts(
                buf.as_ptr().cast::<ENUM_SERVICE_STATUS_PROCESSW>(),
                count as usize,
            ) {
                if item.lpDisplayName.is_null() {
                    continue;
                }
                let len = windows_sys::Win32::Globalization::lstrlenW(item.lpDisplayName);
                let name = String::from_utf16_lossy(std::slice::from_raw_parts(
                    item.lpDisplayName,
                    len as usize,
                ));
                let status = item.ServiceStatusProcess;
                rows.push((
                    name,
                    status.dwProcessId,
                    status.dwCurrentState == SERVICE_RUNNING,
                ));
            }
            if ok != 0 {
                break;
            }
        }
        CloseServiceHandle(scm);
    }
    rows.sort();
    rows
}
