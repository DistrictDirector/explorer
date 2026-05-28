use quartz::load_image;
use quartz::Color;
use quartz::Font;
use quartz::Shared;
use std::sync::Arc;

use flowmango::Canvas;
use flowmango::GameObject;

use crate::preferences::ph;
use crate::preferences::ExplorerSettings;

use crate::components::row::{
    arrow_text, file_label_text, folder_label_text, icon_color_for_file, icon_glyph_for_file,
    icon_text, solid_color_image, Row, RowLayout,
};
use crate::components::state::ExplorerState;

const SELF_SOURCE_FILE: &str = "src/explorer.rs";
const ARROW_COLOR: Color = Color(60, 60, 80, 255);

struct ClipRect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl ClipRect {
    fn from(settings: &ExplorerSettings, viewport_height: f32) -> Self {
        Self {
            x: settings.x,
            y: settings.y,
            w: settings.effective_w(),
            h: viewport_height,
        }
    }
}

#[inline]
fn row_visible(row_top: f32, row_height: f32, clip: &ClipRect) -> bool {
    row_top + row_height > clip.y && row_top < clip.y + clip.h
}

fn straight_svg(row_height: f32, color: Color) -> Vec<u8> {
    let x = 8.0_f32;
    let hex = format!("#{:02x}{:02x}{:02x}", color.0, color.1, color.2);
    let h = row_height as u32;
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="{h}"><line x1="{x}" y1="0" x2="{x}" y2="{row_height}" stroke="{hex}" stroke-width="1.5" stroke-linecap="round"/></svg>"#
    ).into_bytes()
}

fn corner_svg(row_height: f32, color: Color) -> Vec<u8> {
    let x = 8.0_f32;
    let mid_y = row_height * 0.5;
    let corner_r = 8.0_f32.min(mid_y);
    let curve_start = (mid_y - corner_r).max(0.0);
    let hex = format!("#{:02x}{:02x}{:02x}", color.0, color.1, color.2);
    let h = row_height as u32;
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="{h}"><path d="M {x} 0 L {x} {curve_start} Q {x} {mid_y} 16 {mid_y}" fill="none" stroke="{hex}" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/></svg>"#
    ).into_bytes()
}

// ── RowRenderer ───────────────────────────────────────────────────────────────

struct RowRenderer;

impl RowRenderer {
    fn create_all(
        canvas: &mut Canvas,
        state: &Shared<ExplorerState>,
        settings: &ExplorerSettings,
        bold: &Arc<Font>,
        regular: &Arc<Font>,
        icons: &Arc<Font>,
    ) {
        let (rows, scroll_y, viewport_height, selected_path) = {
            let st = state.get();
            (
                st.rows.clone(),
                st.scroll_y,
                st.viewport_height,
                st.selected_path.clone(),
            )
        };

        let clip = ClipRect::from(settings, viewport_height);

        for (index, row) in rows.iter().enumerate() {
            let row_top = Self::row_top_y(settings, index, scroll_y);
            let layout = RowLayout::compute(settings, row.depth, row.is_folder);

            if layout.show_icon && !(row.is_folder && row.depth == 0) {
                Self::add_icon(canvas, index, row, row_top, settings, icons, &layout, &clip);
            }

            if row.is_folder {
                Self::add_folder_label(canvas, index, row, row_top, settings, bold, &layout, &clip);
                if let Some(arrow_x) = layout.arrow_x {
                    Self::add_arrow(canvas, index, row, row_top, settings, icons, arrow_x, &clip);
                }
            } else {
                let is_active = selected_path.as_ref().map_or(false, |p| *p == row.path);
                Self::add_file_label(
                    canvas, index, row, row_top, settings, regular, &layout, &clip, is_active,
                );
            }
        }
    }

    fn remove_all(canvas: &mut Canvas, state: &Shared<ExplorerState>, settings: &ExplorerSettings) {
        ConnectorRenderer::remove(canvas, state);
        for index in 0..settings.max_slots {
            canvas.remove_game_object(&Row::label_object_name(index));
            canvas.remove_game_object(&Row::arrow_object_name(index));
            canvas.remove_game_object(&Row::icon_object_name(index));
        }
    }

    fn reposition_all(
        canvas: &mut Canvas,
        state: &Shared<ExplorerState>,
        settings: &ExplorerSettings,
    ) {
        ConnectorRenderer::reposition_all(canvas, state, settings);

        let (rows, scroll_y, viewport_height) = {
            let st = state.get();
            (st.rows.clone(), st.scroll_y, st.viewport_height)
        };

        let clip = ClipRect::from(settings, viewport_height);

        for (index, row) in rows.iter().enumerate() {
            let row_top = Self::row_top_y(settings, index, scroll_y);
            if !row_visible(row_top, settings.row_height, &clip) {
                continue;
            }

            let layout = RowLayout::compute(settings, row.depth, row.is_folder);
            Self::reposition_label(canvas, index, &row, row_top, &layout, settings, &clip);
            if !(row.is_folder && row.depth == 0) {
                Self::reposition_icon(canvas, index, row_top, &layout, settings, &clip);
            }
            Self::reposition_arrow(canvas, index, &row, row_top, &layout, settings, &clip);
        }
    }

    fn recolor_files(
        canvas: &mut Canvas,
        state: &Shared<ExplorerState>,
        regular: &Arc<Font>,
        settings: &ExplorerSettings,
    ) {
        let (rows, selected_path, hovered_row) = {
            let st = state.get();
            (st.rows.clone(), st.selected_path.clone(), st.hovered_row)
        };

        for (index, row) in rows.iter().enumerate() {
            if row.is_folder {
                continue;
            }
            let is_active = selected_path.as_ref().map_or(false, |p| *p == row.path)
                || hovered_row == Some(index);
            let color = if is_active {
                settings.text()
            } else {
                settings.file()
            };
            let layout = RowLayout::compute(settings, row.depth, false);
            let text = file_label_text(&row, regular, color, settings, layout.available_width);
            if let Some(obj) = canvas.get_game_object_mut(&Row::label_object_name(index)) {
                obj.set_drawable(Box::new(text));
            }
        }
    }

    #[inline]
    fn row_top_y(settings: &ExplorerSettings, index: usize, scroll_y: f32) -> f32 {
        settings.y + index as f32 * settings.row_height - scroll_y
    }

    #[inline]
    fn vertical_center(container_top: f32, container_h: f32, item_h: f32) -> f32 {
        container_top + (container_h - item_h) * 0.5
    }

    fn add_icon(
        canvas: &mut Canvas,
        index: usize,
        row: &Row,
        row_top: f32,
        settings: &ExplorerSettings,
        icons: &Arc<Font>,
        layout: &RowLayout,
        clip: &ClipRect,
    ) {
        let icon_y = Self::vertical_center(row_top, settings.row_height, settings.icon_size);
        let name = Row::icon_object_name(index);
        let (glyph, color) = if row.is_folder {
            let g = if row.is_open {
                ph::FOLDER_OPEN
            } else {
                ph::FOLDER_SIMPLE
            };
            (g, settings.folder_icon())
        } else {
            (
                icon_glyph_for_file(&row.name),
                icon_color_for_file(&row.name, settings),
            )
        };
        let mut obj = GameObject::build(&name)
            .position(layout.icon_x, icon_y)
            .size(settings.icon_size, settings.icon_size)
            .clip()
            .clip_origin(clip.x, clip.y)
            .clip_size(clip.w, clip.h)
            .tag("explorer_icon")
            .finish();
        obj.set_drawable(Box::new(icon_text(glyph, icons, color, settings.icon_size)));
        canvas.add_game_object(name, obj);
    }

    fn add_folder_label(
        canvas: &mut Canvas,
        index: usize,
        row: &Row,
        row_top: f32,
        settings: &ExplorerSettings,
        bold: &Arc<Font>,
        layout: &RowLayout,
        clip: &ClipRect,
    ) {
        let label_y = Self::vertical_center(
            row_top,
            settings.row_height,
            settings.folder_label_font_size,
        );
        let name = Row::label_object_name(index);
        let text_max_px = if layout.arrow_x.is_some() {
            (layout.available_width - settings.chevron_w - settings.arrow_pad).max(0.0)
        } else {
            layout.available_width
        };
        let text = folder_label_text(row, bold, settings, text_max_px);
        let mut obj = GameObject::build(&name)
            .position(layout.label_x, label_y)
            .size(layout.available_width, settings.row_height)
            .clip()
            .clip_origin(clip.x, clip.y)
            .clip_size(clip.w, clip.h)
            .tag("explorer_row")
            .finish();
        obj.set_drawable(Box::new(text));
        canvas.add_game_object(name, obj);
    }

    fn add_file_label(
        canvas: &mut Canvas,
        index: usize,
        row: &Row,
        row_top: f32,
        settings: &ExplorerSettings,
        regular: &Arc<Font>,
        layout: &RowLayout,
        clip: &ClipRect,
        is_active: bool,
    ) {
        let color = if is_active {
            settings.text()
        } else {
            settings.file()
        };
        let label_y =
            Self::vertical_center(row_top, settings.row_height, settings.file_label_font_size);
        let name = Row::label_object_name(index);
        let text = file_label_text(row, regular, color, settings, layout.available_width);
        let mut obj = GameObject::build(&name)
            .position(layout.label_x, label_y)
            .size(layout.available_width, settings.row_height)
            .clip()
            .clip_origin(clip.x, clip.y)
            .clip_size(clip.w, clip.h)
            .tag("explorer_row")
            .finish();
        obj.set_drawable(Box::new(text));
        canvas.add_game_object(name, obj);
    }

    fn add_arrow(
        canvas: &mut Canvas,
        index: usize,
        row: &Row,
        row_top: f32,
        settings: &ExplorerSettings,
        icons: &Arc<Font>,
        arrow_x: f32,
        clip: &ClipRect,
    ) {
        let arrow_y = Self::vertical_center(row_top, settings.row_height, settings.arrow_size);
        let glyph = if row.is_open {
            ph::CARET_DOWN
        } else {
            ph::CARET_RIGHT
        };
        let name = Row::arrow_object_name(index);
        let text = arrow_text(glyph, icons, ARROW_COLOR, settings.arrow_size);
        let mut obj = GameObject::build(&name)
            .position(arrow_x, arrow_y)
            .size(settings.chevron_w, settings.row_height)
            .clip()
            .clip_origin(clip.x, clip.y)
            .clip_size(clip.w, clip.h)
            .tag("explorer_arrow")
            .finish();
        obj.set_drawable(Box::new(text));
        canvas.add_game_object(name, obj);
    }

    fn reposition_label(
        canvas: &mut Canvas,
        index: usize,
        row: &Row,
        row_top: f32,
        layout: &RowLayout,
        settings: &ExplorerSettings,
        clip: &ClipRect,
    ) {
        let text_size = if row.is_folder {
            settings.folder_label_font_size
        } else {
            settings.file_label_font_size
        };
        let label_y = Self::vertical_center(row_top, settings.row_height, text_size);
        if let Some(obj) = canvas.get_game_object_mut(&Row::label_object_name(index)) {
            obj.position = (layout.label_x, label_y);
            obj.set_clip_origin(Some((clip.x, clip.y)));
            obj.set_clip_size(Some((clip.w, clip.h)));
        }
    }

    fn reposition_icon(
        canvas: &mut Canvas,
        index: usize,
        row_top: f32,
        layout: &RowLayout,
        settings: &ExplorerSettings,
        clip: &ClipRect,
    ) {
        if !layout.show_icon {
            return;
        }
        let icon_y = Self::vertical_center(row_top, settings.row_height, settings.icon_size);
        if let Some(obj) = canvas.get_game_object_mut(&Row::icon_object_name(index)) {
            obj.position = (layout.icon_x, icon_y);
            obj.set_clip_origin(Some((clip.x, clip.y)));
            obj.set_clip_size(Some((clip.w, clip.h)));
        }
    }

    fn reposition_arrow(
        canvas: &mut Canvas,
        index: usize,
        row: &Row,
        row_top: f32,
        layout: &RowLayout,
        settings: &ExplorerSettings,
        clip: &ClipRect,
    ) {
        if !row.is_folder {
            return;
        }
        let Some(arrow_x) = layout.arrow_x else {
            return;
        };
        let arrow_y = Self::vertical_center(row_top, settings.row_height, settings.arrow_size);
        if let Some(obj) = canvas.get_game_object_mut(&Row::arrow_object_name(index)) {
            obj.position = (arrow_x, arrow_y);
            obj.set_clip_origin(Some((clip.x, clip.y)));
            obj.set_clip_size(Some((clip.w, clip.h)));
        }
    }
}

struct ConnectorRenderer;

impl ConnectorRenderer {
    fn rebuild(canvas: &mut Canvas, state: &Shared<ExplorerState>, settings: &ExplorerSettings) {
        Self::remove(canvas, state);
        Self::create(canvas, state, settings);
    }

    fn remove(canvas: &mut Canvas, state: &Shared<ExplorerState>) {
        let keys: Vec<String> = std::mem::take(&mut state.get_mut().connector_keys);
        for key in &keys {
            canvas.remove_game_object(key);
        }
    }

    fn create(canvas: &mut Canvas, state: &Shared<ExplorerState>, settings: &ExplorerSettings) {
        let (rows, scroll_y, viewport_height) = {
            let st = state.get();
            (st.rows.clone(), st.scroll_y, st.viewport_height)
        };

        let clip = ClipRect::from(settings, viewport_height);

        // Render the two shared segment images once.
        let straight_img = load_image(&straight_svg(settings.row_height, settings.guide()));
        let corner_img = load_image(&corner_svg(settings.row_height, settings.guide()));

        let groups = Self::sibling_groups(&rows, settings.max_depth);
        let mut keys = Vec::new();

        for (first_row, last_row, depth) in &groups {
            let origin_x = settings.x + settings.pad_left + (*depth as f32 - 1.0) * settings.indent;

            for row_index in *first_row..=*last_row {
                let key = format!("explorer_conn_{first_row}_{depth}_{row_index}");
                let row_y = settings.y + row_index as f32 * settings.row_height - scroll_y;
                let img = if row_index == *last_row {
                    corner_img.clone()
                } else {
                    straight_img.clone()
                };

                let mut obj = GameObject::build(&key)
                    .position(origin_x, row_y)
                    .size(16.0, settings.row_height)
                    .clip()
                    .clip_origin(clip.x, clip.y)
                    .clip_size(clip.w, clip.h)
                    .tag("explorer_connector")
                    .layer(1)
                    .finish();
                obj.set_image(img);
                canvas.add_game_object(key.clone(), obj);
                keys.push(key);
            }
        }

        state.get_mut().connector_keys = keys;
    }

    fn reposition_all(
        canvas: &mut Canvas,
        state: &Shared<ExplorerState>,
        settings: &ExplorerSettings,
    ) {
        let (rows, scroll_y, viewport_height, connector_keys) = {
            let st = state.get();
            (
                st.rows.clone(),
                st.scroll_y,
                st.viewport_height,
                st.connector_keys.clone(),
            )
        };

        let clip = ClipRect::from(settings, viewport_height);
        let groups = Self::sibling_groups(&rows, settings.max_depth);

        let mut key_iter = connector_keys.iter();

        for (first_row, last_row, depth) in &groups {
            let origin_x = settings.x + settings.pad_left + (*depth as f32 - 1.0) * settings.indent;

            for row_index in *first_row..=*last_row {
                let Some(key) = key_iter.next() else { return };
                let row_y = settings.y + row_index as f32 * settings.row_height - scroll_y;

                if let Some(obj) = canvas.get_game_object_mut(key) {
                    obj.position = (origin_x, row_y);
                    obj.set_clip_origin(Some((clip.x, clip.y)));
                    obj.set_clip_size(Some((clip.w, clip.h)));
                }
            }
        }
    }

    fn sibling_groups(rows: &[Row], max_depth: usize) -> Vec<(usize, usize, usize)> {
        let mut groups = vec![];
        let row_count = rows.len();

        for depth in 1..=max_depth {
            let mut index = 0;
            while index < row_count {
                if rows[index].depth < depth {
                    index += 1;
                    continue;
                }

                let block_start = index;
                while index < row_count && rows[index].depth >= depth {
                    index += 1;
                }
                let block_end = index;

                let has_siblings = (block_start..block_end).any(|j| rows[j].depth == depth);
                if has_siblings {
                    groups.push((block_start, block_end - 1, depth));
                }
            }
        }
        groups
    }
}

pub struct Explorer;

impl Explorer {
    pub fn rebuild_rows(
        canvas: &mut Canvas,
        state: &Shared<ExplorerState>,
        settings: &ExplorerSettings,
        bold: &Arc<Font>,
        regular: &Arc<Font>,
        icons: &Arc<Font>,
    ) {
        RowRenderer::remove_all(canvas, state, settings);
        ConnectorRenderer::rebuild(canvas, state, settings);
        RowRenderer::create_all(canvas, state, settings, bold, regular, icons);
    }

    pub fn reposition_rows(
        canvas: &mut Canvas,
        state: &Shared<ExplorerState>,
        settings: &ExplorerSettings,
    ) {
        RowRenderer::reposition_all(canvas, state, settings);
    }

    pub fn recolor_files(
        canvas: &mut Canvas,
        state: &Shared<ExplorerState>,
        regular: &Arc<Font>,
        settings: &ExplorerSettings,
    ) {
        RowRenderer::recolor_files(canvas, state, regular, settings);
    }

    pub fn rebuild_background(
        canvas: &mut Canvas,
        settings: &ExplorerSettings,
        viewport_height: f32,
    ) {
        let width = settings.effective_w();
        if let Some(obj) = canvas.get_game_object_mut("explorer_bg") {
            obj.position = (settings.x, settings.y);
            obj.size = (width, viewport_height);
            obj.set_image(solid_color_image(width, viewport_height, settings.bg()));
        }
    }

    pub fn rebuild_connectors(
        canvas: &mut Canvas,
        state: &Shared<ExplorerState>,
        settings: &ExplorerSettings,
    ) {
        ConnectorRenderer::rebuild(canvas, state, settings);
    }

    pub fn do_resize(
        canvas: &mut Canvas,
        state: &Shared<ExplorerState>,
        settings: &ExplorerSettings,
        viewport_height: f32,
        bold: &Arc<Font>,
        regular: &Arc<Font>,
        icons: &Arc<Font>,
    ) {
        {
            let mut st = state.get_mut();
            st.last_x = settings.x;
            st.last_y = settings.y;
            st.last_width = settings.effective_w();
            st.viewport_height = viewport_height;
            st.recalculate_scroll_max(viewport_height, settings.row_height);
            st.tree_needs_rebuild = false;
            st.scroll_needs_update = false;
        }

        Self::rebuild_background(canvas, settings, viewport_height);
        Self::rebuild_rows(canvas, state, settings, bold, regular, icons);
        Self::reposition_rows(canvas, state, settings);
    }
}

