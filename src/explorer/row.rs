use quartz::{Align, Color, Font, Span, Text};
use quartz::Image;
use quartz::ShapeType;
use image::RgbaImage;
use std::sync::Arc;
use crate::preferences::ExplorerSettings;
use crate::explorer::tree::{TreeNode, NodeKind};

pub mod fa {
    pub const RIGHT: &str = "\u{f054}";
    pub const DOWN:  &str = "\u{f078}";
}

// ── Row ───────────────────────────────────────────────────────────────────────

#[derive(Clone)]
pub struct Row {
    pub name:      String,
    pub depth:     usize,
    pub is_folder: bool,
    pub is_open:   bool,
    pub path:      Vec<usize>,
    pub ancestors: Vec<String>,
}

impl Row {
    pub fn flatten(nodes: &[TreeNode], prefix: &[usize], parent_names: &[String], out: &mut Vec<Row>) {
        for (i, n) in nodes.iter().enumerate() {
            let mut p = prefix.to_vec(); p.push(i);
            let ancestors = parent_names.to_vec();
            match &n.kind {
                NodeKind::File => out.push(Row {
                    name: n.name.clone(), depth: n.depth,
                    is_folder: false, is_open: false, path: p, ancestors,
                }),
                NodeKind::Folder { children, open } => {
                    out.push(Row {
                        name: n.name.clone(), depth: n.depth,
                        is_folder: true, is_open: *open, path: p.clone(),
                        ancestors: ancestors.clone(),
                    });
                    if *open {
                        let mut child_names = ancestors;
                        child_names.push(n.name.clone());
                        Row::flatten(children, &p, &child_names, out);
                    }
                }
            }
        }
    }

    pub fn full_path(&self) -> String {
        if self.ancestors.is_empty() {
            self.name.clone()
        } else {
            format!("{}/{}", self.ancestors.join("/"), self.name)
        }
    }

    pub fn nl(i: usize) -> String { format!("explorer_lb{i}") }
    pub fn na(i: usize) -> String { format!("explorer_ar{i}") }
}

// ── RowLayout ─────────────────────────────────────────────────────────────────

pub struct RowLayout {
    pub label_x:     f32,
    pub label_avail: f32,
    pub arrow_x:     Option<f32>,
}

impl RowLayout {
    const MIN_LABEL_PX: f32 = 8.0;

    pub fn compute(s: &ExplorerSettings, depth: usize, is_folder: bool) -> Self {
        let w          = s.effective_w();
        let right_edge = s.x + w;
        let max_indent = (w * 0.75).max(0.0);
        let indent_px  = (depth.min(s.max_depth) as f32 * s.indent).min(max_indent);
        let label_x    = s.x + s.pad_left + indent_px;

        let chevron_reserve = if is_folder {
            s.arrow_pad + s.chevron_w
        } else {
            s.arrow_pad.min(8.0)
        };

        let arrow_x_raw     = right_edge - chevron_reserve;
        let arrow_x_clamped = arrow_x_raw.max(label_x + Self::MIN_LABEL_PX);

        let (arrow_x, label_avail) = if is_folder {
            if arrow_x_clamped >= right_edge {
                (None, (right_edge - label_x).max(0.0))
            } else {
                let avail = (arrow_x_clamped - label_x - 4.0).max(0.0);
                (Some(arrow_x_clamped), avail)
            }
        } else {
            let avail = (right_edge - label_x - chevron_reserve).max(0.0);
            (None, avail)
        };

        Self { label_x, label_avail, arrow_x }
    }
}

// ── Text helpers ──────────────────────────────────────────────────────────────

pub fn truncate(text: &str, max_px: f32, char_w: f32) -> String {
    if max_px <= 0.0 { return String::new(); }
    let max_chars = (max_px / char_w).floor() as usize;
    let count = text.chars().count();
    if count <= max_chars { return text.to_string(); }
    if max_chars <= 1 { return "…".to_string(); }
    let mut s: String = text.chars().take(max_chars - 1).collect();
    s.push('…');
    s
}

pub fn mk_text(text: &str, font: &Arc<Font>, color: Color, size: f32, lh: f32) -> Text {
    Text::new(
        vec![Span::new(text.to_string(), size, Some(lh), font.clone(), color, 0.0)],
        None, Align::Left, None,
    )
}

pub fn mk_text_two_span(
    dim: &str, bright: &str,
    font: &Arc<Font>,
    dim_color: Color, bright_color: Color,
    size: f32, lh: f32,
) -> Text {
    Text::new(
        vec![
            Span::new(dim.to_string(),    size, Some(lh), font.clone(), dim_color,    0.0),
            Span::new(bright.to_string(), size, Some(lh), font.clone(), bright_color, 0.0),
        ],
        None, Align::Left, None,
    )
}

fn breadcrumb_prefix(row: &Row, max_depth: usize) -> String {
    if row.depth <= max_depth { return String::new(); }
    let relevant: Vec<&str> = row.ancestors.iter()
        .skip(max_depth).map(|s| s.as_str()).collect();
    if relevant.is_empty() { return String::new(); }
    if relevant.len() == 1 { return format!("{}/", relevant[0]); }
    format!("…/{}/", relevant.last().unwrap())
}

pub fn folder_text(row: &Row, font: &Arc<Font>, s: &ExplorerSettings, avail: f32) -> Text {
    let lh        = s.font_size * 1.35;
    let prefix    = breadcrumb_prefix(row, s.max_depth);
    let name_part = format!("{}/", row.name);

    if prefix.is_empty() {
        let label = truncate(&name_part, avail, s.char_w_folder);
        return mk_text(&label, font, s.text(), s.font_size, lh);
    }

    let full      = format!("{}{}", prefix, name_part);
    let truncated = truncate(&full, avail, s.char_w_folder);
    let prefix_len = prefix.chars().count();
    let trunc_len  = truncated.chars().count();

    if trunc_len <= prefix_len {
        return mk_text(&truncated, font, s.crumb(), s.font_size, lh);
    }

    let dim_part:    String = truncated.chars().take(prefix_len).collect();
    let bright_part: String = truncated.chars().skip(prefix_len).collect();
    mk_text_two_span(&dim_part, &bright_part, font, s.crumb(), s.text(), s.font_size, lh)
}

pub fn file_text(row: &Row, font: &Arc<Font>, color: Color, s: &ExplorerSettings, avail: f32) -> Text {
    let lh     = s.file_size * 1.35;
    let prefix = breadcrumb_prefix(row, s.max_depth);

    if prefix.is_empty() {
        let label = truncate(&row.name, avail, s.char_w_file);
        return mk_text(&label, font, color, s.file_size, lh);
    }

    let full      = format!("{}{}", prefix, row.name);
    let truncated = truncate(&full, avail, s.char_w_file);
    let prefix_len = prefix.chars().count();
    let trunc_len  = truncated.chars().count();

    if trunc_len <= prefix_len {
        return mk_text(&truncated, font, s.crumb(), s.file_size, lh);
    }

    let dim_part:    String = truncated.chars().take(prefix_len).collect();
    let bright_part: String = truncated.chars().skip(prefix_len).collect();
    mk_text_two_span(&dim_part, &bright_part, font, s.crumb(), color, s.file_size, lh)
}

pub fn arrow_text(glyph: &str, font: &Arc<Font>, color: Color, size: f32) -> Text {
    Text::new(
        vec![Span::new(glyph.to_string(), size, Some(size * 1.35), font.clone(), color, 0.0)],
        None, Align::Left, None,
    )
}

// ── Solid image helper ────────────────────────────────────────────────────────

pub fn solid(w: f32, h: f32, col: Color) -> Image {
    let mut img = RgbaImage::new(1, 1);
    img.pixels_mut().for_each(|p| *p = image::Rgba([col.0, col.1, col.2, col.3]));
    Image { shape: ShapeType::Rectangle(0.0, (w, h), 0.0), image: img.into(), color: None }
}