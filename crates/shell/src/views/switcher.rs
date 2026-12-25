//! Alt+Tab: live pictures of every window, numbered, filtered by typing.
use crate::state::*;
use crate::ui::*;
use smooth_core::i18n::tr;
use smooth_core::rect;

const PAD: f32 = 12.0;
const HEAD: f32 = 26.0;

/// Columns and tile size for `n` windows on this screen.
fn grid(n: usize, ctx: Ctx) -> (usize, f32, f32) {
    let n = n.max(1);
    let room = (ctx.w * 0.88 - 2.0 * PAD, ctx.h * 0.74 - 2.0 * PAD);
    let tile = |cols: usize| (room.0 / cols as f32).min(242.0).min((room.1 / n.div_ceil(cols) as f32 - HEAD) * 1.6);
    // Fit as many compact tiles per row as the screen allows (up to 6 at full size on 1080p), balanced across rows.
    let most = (1..=n.min(12)).map(tile).fold(0.0, f32::max);
    let cols = (1..=n.min(12)).filter(|c| tile(*c) > most - 0.5).min_by_key(|c| (n.div_ceil(*c), *c)).unwrap_or(1);
    (cols, most, most / 1.6 + HEAD)
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    let n = st.switch.len();
    let filter = if st.draft(Field::Filter).is_empty() { 0.0 } else { 40.0 };
    if n == 0 {
        return (380.0, 130.0 + filter);
    }
    let (cols, w, h) = grid(n, ctx);
    ((cols as f32 * w + 2.0 * PAD).max(260.0), n.div_ceil(cols) as f32 * h + 2.0 * PAD + filter)
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    if !st.draft(Field::Filter).is_empty() {
        let mut f = a.cut_top(34.0);
        a.cut_top(6.0);
        ui.p.icon(g::SEARCH, f.cut_left(28.0), 14.0, c.dim);
        ui.edit(f, Field::Filter, "", 14.0);
    }
    if st.switch.is_empty() {
        return ui.empty(a, g::WINDOW, tr("No windows"), if st.draft(Field::Filter).is_empty() { "" } else { tr("Nothing matches") });
    }
    let (cols, w, h) = grid(st.switch.len(), ui.ctx);
    let left = a.cx() - cols as f32 * w / 2.0;
    for (i, hwnd) in st.switch.iter().enumerate() {
        let Some(win) = st.wins.iter().find(|x| x.hwnd == *hwnd) else { continue };
        let id = st.owner.get(hwnd).cloned().unwrap_or_default();
        let r = rect(left + (i % cols) as f32 * w, a.y + (i / cols) as f32 * h, w, h).inset(4.0, 4.0);
        let on = i == st.selected;
        if on {
            ui.out.ring = Some((r, 16.0));
        }
        let s = ui.spot(r, &win.title, 14.0, Act::Window(*hwnd));
        s.role = Role::Radio(on);
        s.glow = None;
        let mut t = rect(r.x + 8.0, r.y + 3.0, r.w - 12.0, 20.0);
        ui.picture(&IconRef::App(id.clone()), t.cut_left(16.0).center(15.0, 15.0));
        t.cut_left(6.0);
        if i < 9 {
            ui.center(&(i + 1).to_string(), t.cut_right(16.0), 10.5, 600, c.faint);
        }
        ui.text(&win.title, t, 11.5, if on { 600 } else { 400 }, if on { c.text } else { c.dim });
        let shot = rect(r.x + 6.0, r.y + 24.0, r.w - 12.0, r.h - 30.0);
        ui.p.fill(shot, 10.0, c.card);
        if win.minimized {
            ui.picture(&IconRef::App(id), shot.center(36.0, 36.0));
        } else {
            ui.out.thumbs.push((*hwnd, shot));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn any_number_of_windows_fits_the_screen() {
        for (w, h) in [(1920.0, 1080.0), (1366.0, 768.0), (1080.0, 1920.0), (2560.0, 1440.0)] {
            let ctx = Ctx { apps: 0, monitor: 0, w, h };
            for n in 1..60 {
                let (cols, tw, th) = grid(n, ctx);
                assert!(cols as f32 * tw + 2.0 * PAD <= w && n.div_ceil(cols) as f32 * th + 2.0 * PAD <= h * 0.8, "{n} on {w}x{h}");
                assert!(tw > 40.0, "{n} on {w}x{h}: {tw}");
            }
        }
    }

    #[test]
    fn wide_rather_than_tall() {
        let ctx = Ctx { apps: 10, monitor: 1, w: 1920.0, h: 1080.0 };
        let cols = |n| grid(n, ctx).0;
        assert_eq!((cols(1), cols(2), cols(3), cols(4)), (1, 2, 3, 4));
        assert_eq!((cols(5), cols(6), cols(7), cols(8), cols(12), cols(14)), (5, 6, 4, 4, 6, 5));
    }
}
