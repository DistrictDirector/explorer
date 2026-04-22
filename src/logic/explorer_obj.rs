use quartz::Shared;
use std::sync::Arc;
use quartz::Font;

use flowmango::GameObject;
use flowmango::Canvas;
use crate::preferences::ExplorerSettings;
use crate::explorer::Explorer;
use crate::explorer::state::State;

pub fn register(
    cv:           &mut Canvas,
    state:        Shared<State>,
    settings:     Shared<ExplorerSettings>,
    fb:           Arc<Font>,
    fr:           Arc<Font>,
    fat:          Arc<Font>,
    on_file_open: Option<Box<dyn Fn(&str) + 'static>>,
) {
    let file_open_cb: Shared<Option<Box<dyn Fn(&str)>>> = Shared::new(on_file_open);

    // ── Click ─────────────────────────────────────────────────────────────────
    let sc       = state.clone();
    let s_click  = settings.clone();
    cv.on_mouse_press(move |_cv, _btn, (cx, cy)| {
        let file_path = sc.get_mut().click(cx, cy, &s_click.get());
        if let Some(path) = file_path {
            if let Some(cb) = &*file_open_cb.get() {
                cb(&path);
            }
        }
    });

    // ── Hover ─────────────────────────────────────────────────────────────────
    let sm      = state.clone();
    let s_hover = settings.clone();
    cv.on_mouse_move(move |_cv, (mx, my)| {
        sm.get_mut().hover(mx, my, &s_hover.get());
    });

    // ── Scroll ────────────────────────────────────────────────────────────────
    let sc2      = state.clone();
    let s_scroll = settings.clone();
    cv.on_mouse_scroll(move |cv, (_dx, dy)| {
        let s = s_scroll.get();
        let st = sc2.get();
        let in_x = cv.mouse_position().map_or(false, |(mx, _)| mx >= s.x && mx <= s.x + s.effective_w());
        let in_y = cv.mouse_position().map_or(false, |(_, my)| my >= s.y && my <= s.y + st.last_vh);
        drop(st);
        if !in_x || !in_y { return; }
        let vh = sc2.get().last_vh;
        sc2.get_mut().update_scroll_max(vh, s.row_height);
        sc2.get_mut().scroll_by(dy * s.scroll_speed, s.scroll_speed_max);
    });

    // ── Update ────────────────────────────────────────────────────────────────
    let state_u    = state.clone();
    let settings_u = settings.clone();

    cv.on_update(move |cv| {
        let (_vw, vh) = cv.canvas_size();
        let s = settings_u.get();

        if settings_u.changed() {
            let mut st = state_u.get_mut();
            st.update_scroll_max(vh, s.row_height);
            st.dirty_tree   = true;
            st.dirty_scroll = true;
            drop(st);
            Explorer::rebuild_bg(cv, &s, vh);
        }

        if state_u.get().dirty_tree {
            state_u.get_mut().dirty_tree = false;
            Explorer::remove_row_objects(cv, s.max_slots);
            Explorer::create_row_objects(cv, &state_u, &s, &fb, &fr, &fat);
            state_u.get_mut().dirty_scroll = true;
        }

        if state_u.get().dirty_scroll {
            state_u.get_mut().dirty_scroll = false;
            Explorer::reposition_rows(cv, &state_u, &s);
        }

        if state_u.get().dirty_hover {
            state_u.get_mut().dirty_hover = false;
            Explorer::recolor_files(cv, &state_u, &fr, &s);
        }
    });
}