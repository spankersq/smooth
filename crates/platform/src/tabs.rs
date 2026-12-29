//! The tabs of a browser, as it tells them to screen readers.
use crate::util::hwnd;
use smooth_core::tasks::{named, Named};
use std::time::Duration;
use windows::core::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::*;

/// Go to the tab that plays `song` in one of these windows, and say which window that was.
/// Asks other programs, so not for the thread of the interface.
pub fn show(windows: &[isize], song: &str) -> Option<isize> {
    let a = unsafe { client() }.ok()?;
    // A browser starts telling only when it is asked for the first time, and then bit by bit.
    let mut before = 0;
    for _ in 0..8 {
        let mut found: Option<(Named, bool, isize, IUIAutomationElement)> = None;
        let mut count = 0;
        for w in windows {
            for (name, chosen, tab) in unsafe { tabs(&a, *w) }.unwrap_or_default() {
                count += 1;
                let Some(how) = named(&name, song) else { continue };
                // Of two that fit equally well, the one that is looked at.
                if found.as_ref().is_none_or(|f| (how, !chosen) < (f.0, !f.1)) && !unsafe { on_a_page(&a, &tab) } {
                    found = Some((how, chosen, *w, tab));
                }
            }
        }
        if let Some((_, chosen, w, tab)) = found {
            let done = chosen || unsafe { tab.GetCurrentPatternAs::<IUIAutomationSelectionItemPattern>(UIA_SelectionItemPatternId).and_then(|p| p.Select()) }.is_ok();
            return done.then_some(w);
        }
        if count > 0 && count == before {
            break;
        }
        before = count;
        std::thread::sleep(Duration::from_millis(200));
    }
    None
}
unsafe fn client() -> Result<IUIAutomation> {
    unsafe {
        let a: IUIAutomation2 = CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER)?;
        // Nobody waits longer than that for a browser that hangs.
        a.SetConnectionTimeout(500)?;
        a.SetTransactionTimeout(1000)?;
        a.cast()
    }
}
/// The name of each tab, whether it is the one in front, and the tab itself.
unsafe fn tabs(a: &IUIAutomation, w: isize) -> Result<Vec<(String, bool, IUIAutomationElement)>> {
    unsafe {
        let what = a.CreatePropertyCondition(UIA_ControlTypePropertyId, &VARIANT::from(UIA_TabItemControlTypeId.0))?;
        let with = a.CreateCacheRequest()?;
        with.AddProperty(UIA_NamePropertyId)?;
        with.AddProperty(UIA_SelectionItemIsSelectedPropertyId)?;
        let all = a.ElementFromHandle(hwnd(w))?.FindAllBuildCache(TreeScope_Descendants, &what, &with)?;
        let one = |i| -> Result<_> {
            let t = all.GetElement(i)?;
            let chosen = t.GetCachedPropertyValue(UIA_SelectionItemIsSelectedPropertyId).and_then(|v| bool::try_from(&v)).unwrap_or(false);
            Ok((t.CachedName()?.to_string(), chosen, t))
        };
        Ok((0..all.Length()?).filter_map(|i| one(i).ok()).collect())
    }
}
/// Web pages have tabs of their own, which are none of our business.
unsafe fn on_a_page(a: &IUIAutomation, tab: &IUIAutomationElement) -> bool {
    unsafe {
        let Ok(up) = a.ControlViewWalker() else { return true };
        let mut e = tab.clone();
        for _ in 0..64 {
            match up.GetParentElement(&e) {
                Ok(p) if p.CurrentControlType().is_ok_and(|t| t == UIA_DocumentControlTypeId) => return true,
                Ok(p) => e = p,
                // The desktop has no parent.
                Err(_) => return false,
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    /// SMOOTH_WINDOW: the handles of the windows of a browser. SMOOTH_SONG: part of the name of a tab.
    #[test]
    #[ignore = "needs a browser with several tabs, and changes the one in front"]
    fn goes_to_a_tab() {
        let var = |k| std::env::var(k).unwrap();
        let w: Vec<isize> = var("SMOOTH_WINDOW").split(',').map(|h| h.trim().parse().unwrap()).collect();
        let since = std::time::Instant::now();
        crate::util::thread("test", move || {
            println!("went to {:?} in {:?}", super::show(&w, &std::env::var("SMOOTH_SONG").unwrap()), since.elapsed());
        });
        std::thread::sleep(std::time::Duration::from_secs(3));
    }
}
