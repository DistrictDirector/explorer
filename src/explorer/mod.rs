pub mod tree;
pub mod row;
pub mod state;

use ramp::prism;
use quartz::Shared;
use std::sync::Arc;
use quartz::Font;

use flowmango::LayerId;

use flowmango::Canvas;
use flowmango::GameObject;

use crate::preferences::ExplorerSettings;
use crate::explorer::row::{Row, RowLayout, solid, folder_text, file_text, arrow_text, fa};
use crate::explorer::state::State;

const SOURCE_FILE: &str = "src/lib.rs";

pub struct Explorer;

impl Explorer {
    pub fn create_row_objects(
        cv:       &mut Canvas,
        state:    &Shared<State>,
        settings: &ExplorerSettings,
        fb:       &Arc<Font>,
        fr:       &Arc<Font>,
        fat:      &Arc<Font>,
    ) {
        let st     = state.get();
        let scroll = st.scroll_y;
        let s      = settings;
        let clip_x = s.x;
        let clip_y = s.y;
        let clip_w = s.effective_w();
        let clip_h = st.last_vh;

        for (i, row) in st.rows.iter().enumerate() {
            let row_y  = s.y + i as f32 * s.row_height - scroll;
            let layout = RowLayout::compute(s, row.depth, row.is_folder);
            let lname  = Row::nl(i);

            if row.is_folder {
                let text    = folder_text(row, fb, s, layout.label_avail);
                let v_label = row_y + (s.row_height - s.font_size) * 0.5;
                let mut lo  = GameObject::build(&lname)
                    .position(layout.label_x, v_label)
                    .size(layout.label_avail, s.row_height)
                    .clip()
                    .clip_origin(clip_x, clip_y)
                    .clip_size(clip_w, clip_h)
                    .tag("explorer_row")
                    .finish();
                lo.set_drawable(Box::new(text));
                cv.add_game_object(lname, lo);

                if let Some(ax) = layout.arrow_x {
                    let aname   = Row::na(i);
                    let glyph   = if row.is_open { fa::DOWN } else { fa::RIGHT };
                    let v_arrow = row_y + (s.row_height - s.arrow_size) * 0.5;
                    let atext   = arrow_text(glyph, fat, s.text(), s.arrow_size);
                    let mut ao  = GameObject::build(&aname)
                        .position(ax, v_arrow)
                        .size(s.chevron_w, s.row_height)
                        .clip()
                        .clip_origin(clip_x, clip_y)
                        .clip_size(clip_w, clip_h)
                        .tag("explorer_arrow")
                        .finish();
                    ao.set_drawable(Box::new(atext));
                    cv.add_game_object(aname, ao);
                }
            } else {
                let color   = if st.is_selected(i) { s.text() } else { s.file() };
                let text    = file_text(row, fr, color, s, layout.label_avail);
                let v_label = row_y + (s.row_height - s.file_size) * 0.5;
                let mut lo  = GameObject::build(&lname)
                    .position(layout.label_x, v_label)
                    .size(layout.label_avail, s.row_height)
                    .clip()
                    .clip_origin(clip_x, clip_y)
                    .clip_size(clip_w, clip_h)
                    .tag("explorer_row")
                    .finish();
                lo.set_drawable(Box::new(text));
                cv.add_game_object(lname, lo);
            }
        }
    }

    pub fn remove_row_objects(cv: &mut Canvas, max_slots: usize) {
        for i in 0..max_slots {
            cv.remove_game_object(&Row::nl(i));
            cv.remove_game_object(&Row::na(i));
        }
    }

    pub fn reposition_rows(cv: &mut Canvas, state: &Shared<State>, s: &ExplorerSettings) {
        let st     = state.get();
        let scroll = st.scroll_y;
        let clip_x = s.x;
        let clip_y = s.y;
        let clip_w = s.effective_w();
        let clip_h = st.last_vh;

        for (i, row) in st.rows.iter().enumerate() {
            let row_y  = s.y + i as f32 * s.row_height - scroll;
            let layout = RowLayout::compute(s, row.depth, row.is_folder);
            let v_label = if row.is_folder {
                row_y + (s.row_height - s.font_size) * 0.5
            } else {
                row_y + (s.row_height - s.file_size) * 0.5
            };

            if let Some(o) = cv.get_game_object_mut(&Row::nl(i)) {
                o.position = (layout.label_x, v_label);
                o.set_clip_origin(Some((clip_x, clip_y)));
                o.set_clip_size(Some((clip_w, clip_h)));
            }

            if row.is_folder {
                if let Some(ax) = layout.arrow_x {
                    let v_arrow = row_y + (s.row_height - s.arrow_size) * 0.5;
                    if let Some(o) = cv.get_game_object_mut(&Row::na(i)) {
                        o.position = (ax, v_arrow);
                        o.set_clip_origin(Some((clip_x, clip_y)));
                        o.set_clip_size(Some((clip_w, clip_h)));
                    }
                }
            }
        }
    }

    pub fn recolor_files(cv: &mut Canvas, state: &Shared<State>, fr: &Arc<Font>, s: &ExplorerSettings) {
        let st      = state.get();
        let hovered = st.hovered;

        for (i, row) in st.rows.iter().enumerate() {
            if row.is_folder { continue; }
            let color  = if st.is_selected(i) || hovered == Some(i) { s.text() } else { s.file() };
            let layout = RowLayout::compute(s, row.depth, false);
            let text   = file_text(row, fr, color, s, layout.label_avail);
            if let Some(o) = cv.get_game_object_mut(&Row::nl(i)) {
                o.set_drawable(Box::new(text));
            }
        }
    }

    pub fn rebuild_bg(cv: &mut Canvas, s: &ExplorerSettings, vh: f32) {
        let w = s.effective_w();
        if let Some(o) = cv.get_game_object_mut("explorer_bg") {
            o.position = (s.x, s.y);
            o.size     = (w, vh);
            o.set_image(solid(w, vh, s.bg()));
        }
    }

    pub fn do_resize(
        cv:    &mut Canvas,
        state: &Shared<State>,
        s:     &ExplorerSettings,
        vh:    f32,
        fb:    &Arc<Font>,
        fr:    &Arc<Font>,
        fat:   &Arc<Font>,
    ) {
        {
            let mut st = state.get_mut();
            st.last_x  = s.x;
            st.last_y  = s.y;
            st.last_w  = s.effective_w();
            st.last_vh = vh;
            st.update_scroll_max(vh, s.row_height);
            st.dirty_tree   = false;
            st.dirty_scroll = false;
        }
        Self::rebuild_bg(cv, s, vh);
        Self::remove_row_objects(cv, s.max_slots);
        Self::create_row_objects(cv, state, s, fb, fr, fat);
        Self::reposition_rows(cv, state, s);
    }

    pub fn watch_source_file(cv: &mut Canvas, settings: Shared<ExplorerSettings>) {
        cv.watch_source(SOURCE_FILE, settings);
    }
}