use image::RgbaImage;
use quartz::Image;
use quartz::ShapeType;
use quartz::{Align, Color, Font, Span, Text};
use std::sync::Arc;

use crate::components::tree::{NodeKind, TreeNode};
use crate::preferences::ph;
use crate::preferences::ExplorerSettings;

const MIN_LABEL_WIDTH_PX: f32 = 32.0;
const MIN_ICON_ROOM_PX: f32 = 20.0;
const LABEL_ICON_GAP_PX: f32 = 4.0;

#[derive(Clone)]
pub struct Row {
    pub name: String,
    pub depth: usize,
    pub is_folder: bool,
    pub is_open: bool,
    pub path: Vec<usize>,
    pub ancestors: Vec<String>,
}

impl Row {
    pub fn flatten(
        nodes: &[TreeNode],
        path_prefix: &[usize],
        ancestors: &[String],
        out: &mut Vec<Row>,
    ) {
        for (index, node) in nodes.iter().enumerate() {
            let mut node_path = path_prefix.to_vec();
            node_path.push(index);

            match &node.kind {
                NodeKind::File => {
                    out.push(Row::file(node, node_path, ancestors.to_vec()));
                }
                NodeKind::Folder { children, open } => {
                    out.push(Row::folder(
                        node,
                        node_path.clone(),
                        ancestors.to_vec(),
                        *open,
                    ));
                    if *open {
                        let mut child_ancestors = ancestors.to_vec();
                        child_ancestors.push(node.name.clone());
                        Self::flatten(children, &node_path, &child_ancestors, out);
                    }
                }
            }
        }
    }

    pub fn relative_path(&self) -> String {
        if self.ancestors.is_empty() {
            self.name.clone()
        } else {
            format!("{}/{}", self.ancestors.join("/"), self.name)
        }
    }

    pub fn label_object_name(i: usize) -> String {
        format!("explorer_label_{i}")
    }
    pub fn arrow_object_name(i: usize) -> String {
        format!("explorer_arrow_{i}")
    }
    pub fn icon_object_name(i: usize) -> String {
        format!("explorer_icon_{i}")
    }

    fn file(node: &TreeNode, path: Vec<usize>, ancestors: Vec<String>) -> Self {
        Self {
            name: node.name.clone(),
            depth: node.depth,
            is_folder: false,
            is_open: false,
            path,
            ancestors,
        }
    }

    fn folder(node: &TreeNode, path: Vec<usize>, ancestors: Vec<String>, open: bool) -> Self {
        Self {
            name: node.name.clone(),
            depth: node.depth,
            is_folder: true,
            is_open: open,
            path,
            ancestors,
        }
    }
}

pub struct RowLayout {
    pub icon_x: f32,
    pub label_x: f32,
    pub available_width: f32,
    pub arrow_x: Option<f32>,
    pub show_icon: bool,
}

impl RowLayout {
    pub fn compute(settings: &ExplorerSettings, depth: usize, is_folder: bool) -> Self {
        let panel_width = settings.effective_w();
        let right_edge = settings.x + panel_width;
        let indent_px = depth.min(settings.max_depth) as f32 * settings.indent;
        let icon_x = settings.x + settings.pad_left + indent_px;

        let icon_plus_gap = settings.icon_size + settings.icon_gap;
        let min_room_for_both = icon_plus_gap + MIN_LABEL_WIDTH_PX;

        let show_icon = right_edge - icon_x >= min_room_for_both;
        let label_x = if show_icon {
            icon_x + icon_plus_gap
        } else {
            icon_x
        };

        // Label gets the full remaining width — the arrow floats on top of it.
        let available_width = (right_edge - label_x).max(0.0);

        // Arrow is positioned at the right edge, overlapping the label.
        // It has no bearing on available_width so text is never truncated early.
        let arrow_x = if is_folder {
            let ax = right_edge - settings.chevron_w - settings.arrow_pad;
            if ax >= label_x {
                Some(ax)
            } else {
                None
            }
        } else {
            None
        };

        Self {
            icon_x,
            label_x,
            available_width,
            arrow_x,
            show_icon,
        }
    }
}

pub fn icon_glyph_for_file(name: &str) -> &'static str {
    let lower = name.to_ascii_lowercase();
    match () {
        _ if lower.ends_with(".rs") => ph::FILE_RS,
        _ if lower.ends_with(".js") || lower.ends_with(".jsx") => ph::FILE_JS,
        _ if lower.ends_with(".ts") || lower.ends_with(".tsx") => ph::FILE_TS,
        _ if lower.ends_with(".py") => ph::FILE_PY,
        _ if lower.ends_with(".css") => ph::FILE_CSS,
        _ if lower.ends_with(".html") || lower.ends_with(".htm") => ph::FILE_HTML,
        _ if lower.ends_with(".zip") || lower.ends_with(".tar") || lower.ends_with(".gz") => {
            ph::FILE_ZIP
        }
        _ if lower.ends_with(".md") => ph::FILE_MD,
        _ if lower.ends_with(".toml") => ph::GEAR,
        _ if lower.ends_with(".json") => ph::BRACKETS_CURLY,
        _ if lower.ends_with(".lock") => ph::FILE_LOCK,
        _ if lower.ends_with(".db") => ph::DATABASE,
        _ if lower.ends_with(".c") || lower.ends_with(".h") || lower.ends_with(".cpp") => {
            ph::FILE_CODE
        }
        _ if lower.ends_with(".txt") => ph::FILE_TEXT,
        _ => ph::FILE,
    }
}

pub fn icon_color_for_file(name: &str, settings: &ExplorerSettings) -> Color {
    let lower = name.to_ascii_lowercase();
    match () {
        _ if lower.ends_with(".rs") => Color(180, 120, 60, 255),
        _ if lower.ends_with(".json") || lower.ends_with(".toml") => Color(160, 150, 80, 255),
        _ if lower.ends_with(".md") => Color(100, 140, 180, 255),
        _ if lower.ends_with(".db") => Color(80, 160, 160, 255),
        _ if lower.ends_with(".lock") => Color(80, 80, 100, 255),
        _ => settings.file(),
    }
}

pub fn folder_label_text(
    row: &Row,
    font: &Arc<Font>,
    settings: &ExplorerSettings,
    max_px: f32,
) -> Text {
    let line_height = settings.folder_label_font_size * 1.4;
    let prefix = breadcrumb_prefix(row, settings.max_depth);
    let name_with_slash = format!("{}/", row.name);

    if prefix.is_empty() {
        let label = truncate_to_width(&name_with_slash, max_px, settings.char_w_folder);
        return single_span_text(
            &label,
            font,
            settings.text(),
            settings.folder_label_font_size,
            line_height,
        );
    }

    two_span_text_truncated(
        &prefix,
        &name_with_slash,
        font,
        settings.crumb(),
        settings.text(),
        settings.folder_label_font_size,
        line_height,
        max_px,
        settings.char_w_folder,
    )
}

pub fn file_label_text(
    row: &Row,
    font: &Arc<Font>,
    color: Color,
    settings: &ExplorerSettings,
    max_px: f32,
) -> Text {
    let line_height = settings.file_label_font_size * 1.4;
    let prefix = breadcrumb_prefix(row, settings.max_depth);

    if prefix.is_empty() {
        let label = truncate_to_width(&row.name, max_px, settings.char_w_file);
        return single_span_text(
            &label,
            font,
            color,
            settings.file_label_font_size,
            line_height,
        );
    }

    two_span_text_truncated(
        &prefix,
        &row.name,
        font,
        settings.crumb(),
        color,
        settings.file_label_font_size,
        line_height,
        max_px,
        settings.char_w_file,
    )
}

pub fn icon_text(glyph: &str, font: &Arc<Font>, color: Color, size: f32) -> Text {
    let line_height = size * 1.2;
    single_span_text(glyph, font, color, size, line_height)
}

pub fn arrow_text(glyph: &str, font: &Arc<Font>, color: Color, size: f32) -> Text {
    let line_height = size * 1.2;
    single_span_text(glyph, font, color, size, line_height)
}

pub fn solid_color_image(width: f32, height: f32, color: Color) -> Image {
    let mut img = RgbaImage::new(1, 1);
    img.pixels_mut().for_each(|p| {
        *p = image::Rgba([color.0, color.1, color.2, color.3]);
    });
    Image {
        shape: ShapeType::Rectangle(0.0, (width, height), 0.0),
        image: img.into(),
        color: None,
    }
}

fn breadcrumb_prefix(row: &Row, max_depth: usize) -> String {
    if row.depth <= max_depth {
        return String::new();
    }

    let relevant: Vec<&str> = row
        .ancestors
        .iter()
        .skip(max_depth)
        .map(|s| s.as_str())
        .collect();

    match relevant.as_slice() {
        [] => String::new(),
        [one] => format!("{one}/"),
        _ => format!("…/{}/", relevant.last().unwrap()),
    }
}

fn truncate_to_width(text: &str, max_px: f32, char_width: f32) -> String {
    if max_px <= 0.0 {
        return String::new();
    }

    let max_chars = (max_px / char_width).floor() as usize;
    let char_count = text.chars().count();

    if char_count <= max_chars {
        return text.to_string();
    }
    if max_chars <= 1 {
        return "…".to_string();
    }

    let mut truncated: String = text.chars().take(max_chars - 1).collect();
    truncated.push('…');
    truncated
}

fn single_span_text(
    text: &str,
    font: &Arc<Font>,
    color: Color,
    size: f32,
    line_height: f32,
) -> Text {
    Text::new(
        vec![Span::new(
            text.to_string(),
            size,
            Some(line_height),
            font.clone(),
            color,
            0.0,
        )],
        None,
        Align::Left,
        None,
    )
}

fn two_span_text_truncated(
    prefix: &str,
    bright: &str,
    font: &Arc<Font>,
    dim_color: Color,
    bright_color: Color,
    size: f32,
    line_height: f32,
    max_px: f32,
    char_width: f32,
) -> Text {
    let full = format!("{prefix}{bright}");
    let truncated = truncate_to_width(&full, max_px, char_width);
    let prefix_len = prefix.chars().count();
    let trunc_len = truncated.chars().count();

    if trunc_len <= prefix_len {
        return single_span_text(&truncated, font, dim_color, size, line_height);
    }

    let dim_part: String = truncated.chars().take(prefix_len).collect();
    let bright_part: String = truncated.chars().skip(prefix_len).collect();

    Text::new(
        vec![
            Span::new(
                dim_part,
                size,
                Some(line_height),
                font.clone(),
                dim_color,
                0.0,
            ),
            Span::new(
                bright_part,
                size,
                Some(line_height),
                font.clone(),
                bright_color,
                0.0,
            ),
        ],
        None,
        Align::Left,
        None,
    )
}

