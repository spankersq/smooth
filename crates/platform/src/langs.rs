//! Installed Windows keyboard layouts / input languages and switching between them.
use crate::util::hwnd;
use windows::Win32::Foundation::*;
use windows::Win32::Globalization::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub hkl: isize,
    /// Short 3-letter uppercase code like `ENG`, `ESP`, `FRA`.
    pub code: String,
    /// Human-readable name like `English (United States)`.
    pub name: String,
}

fn locale_str(lcid: u32, kind: u32) -> String {
    let mut buf = [0u16; 128];
    let n = unsafe { GetLocaleInfoW(lcid, kind, Some(&mut buf)) };
    if n <= 1 {
        return String::new();
    }
    String::from_utf16_lossy(&buf[..(n - 1) as usize])
}

/// All currently loaded keyboard layouts on this desktop.
pub fn list() -> Vec<Layout> {
    let count = unsafe { GetKeyboardLayoutList(None) };
    if count <= 0 {
        return vec![];
    }
    let mut hkls = vec![HKL::default(); count as usize];
    let n = unsafe { GetKeyboardLayoutList(Some(&mut hkls)) }.max(0) as usize;
    let mut out = Vec::with_capacity(n);
    for hkl in &hkls[..n] {
        let raw = hkl.0 as isize;
        let lang_id = (raw as usize & 0xffff) as u32;
        let mut code = locale_str(lang_id, LOCALE_SISO639LANGNAME2).to_uppercase();
        if code.is_empty() {
            code = locale_str(lang_id, LOCALE_SABBREVLANGNAME).to_uppercase();
        }
        let name = locale_str(lang_id, LOCALE_SLOCALIZEDDISPLAYNAME);
        if code.is_empty() && name.is_empty() {
            continue;
        }
        if !out.iter().any(|l: &Layout| l.hkl == raw) {
            out.push(Layout { hkl: raw, code, name });
        }
    }
    out
}

/// Active keyboard layout `HKL` for the foreground (or given) window.
pub fn current(target_hwnd: isize) -> isize {
    unsafe {
        let w = if target_hwnd != 0 { hwnd(target_hwnd) } else { GetForegroundWindow() };
        let thread = GetWindowThreadProcessId(w, None);
        GetKeyboardLayout(thread).0 as isize
    }
}

/// Ask the target window (and current thread) to switch to `hkl`.
pub fn switch(target_hwnd: isize, hkl: isize) {
    unsafe {
        let layout = HKL(hkl as _);
        let _ = ActivateKeyboardLayout(layout, KLF_SETFORPROCESS);
        let w = if target_hwnd != 0 { hwnd(target_hwnd) } else { GetForegroundWindow() };
        if !w.is_invalid() {
            let _ = PostMessageW(Some(w), WM_INPUTLANGCHANGEREQUEST, WPARAM(0), LPARAM(hkl));
        }
    }
}
