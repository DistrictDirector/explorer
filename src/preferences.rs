use quartz::{Color, FromSource, SourceSettings};

pub mod ph {
    pub const CARET_RIGHT:    &str = "\u{f054}";
    pub const CARET_DOWN:     &str = "\u{f078}";
    pub const FOLDER_SIMPLE:  &str = "\u{f07b}";
    pub const FOLDER_OPEN:    &str = "\u{f07c}";
    pub const FILE:           &str = "\u{f016}";
    pub const FILE_TEXT:      &str = "\u{f0f6}";
    pub const FILE_CODE:      &str = "\u{f121}";
    pub const FILE_RS:        &str = "\u{f121}";
    pub const FILE_JS:        &str = "\u{f121}";
    pub const FILE_TS:        &str = "\u{f121}";
    pub const FILE_PY:        &str = "\u{f121}";
    pub const FILE_CSS:       &str = "\u{f121}";
    pub const FILE_HTML:      &str = "\u{f121}";
    pub const FILE_ZIP:       &str = "\u{f1c6}";
    pub const FILE_MD:        &str = "\u{f0f6}";
    pub const FILE_LOCK:      &str = "\u{f023}";
    pub const DATABASE:       &str = "\u{f1c0}";
    pub const BRACKETS_CURLY: &str = "\u{f121}";
    pub const GEAR:           &str = "\u{f013}";
}

fn parse_hex_color(hex: &str) -> Color {
    let digits = hex.trim_start_matches('#');
    let value  = u32::from_str_radix(digits, 16).unwrap_or(0);
    Color(
        ((value >> 16) & 0xFF) as u8,
        ((value >>  8) & 0xFF) as u8,
        ( value        & 0xFF) as u8,
        255,
    )
}

#[derive(Clone)]
pub struct ExplorerSettings {
    pub x:          f32,
    pub y:          f32,
    pub w:          f32,
    pub min_width:  f32,
    pub max_width:  f32,

    pub project_root: String,
    pub tree_file:    String,

    pub row_height: f32,
    pub max_slots:  usize,
    pub max_depth:  usize,

    pub indent:    f32,
    pub pad_left:  f32,

    pub arrow_pad:  f32,
    pub arrow_size: f32,
    pub chevron_w:  f32,

    pub font_size: f32,
    pub file_size: f32,

    pub icon_size: f32,
    pub icon_gap:  f32,

    pub char_w_folder: f32,
    pub char_w_file:   f32,

    pub scroll_speed:     f32,
    pub scroll_speed_max: f32,
    pub scroll_friction:  f32,

    pub color_bg:          String,
    pub color_text:        String,
    pub color_file:        String,
    pub color_crumb:       String,
    pub color_folder_icon: String,
    pub color_guide:       String,

    pub guide_width:  f32,
    pub guide_radius: f32,
}

impl Default for ExplorerSettings {
    fn default() -> Self {
        Self {
            x:          0.0,
            y:          0.0,
            w:          240.0,
            min_width:  160.0,
            max_width:  f32::INFINITY,

            project_root: String::new(),
            tree_file:    "tree.json".into(),

            row_height: 24.0,
            max_slots:  120,
            max_depth:  12,

            indent:   14.0,
            pad_left:  8.0,

            arrow_pad:  6.0,
            arrow_size: 10.0,
            chevron_w:  14.0,

            font_size: 12.0,
            file_size: 12.0,

            icon_size: 13.0,
            icon_gap:  10.0,

            char_w_folder: 7.0,
            char_w_file:   6.6,

            scroll_speed:     8.0,
            scroll_speed_max: 400.0,
            scroll_friction:  0.82,

            color_bg:          "#000000".into(),
            color_text:        "#ffffff".into(),
            color_file:        "#666677".into(),
            color_crumb:       "#444455".into(),
            color_folder_icon: "#8b7ec8".into(),
            color_guide:       "#1a1a2e".into(),

            guide_width:  1.0,
            guide_radius: 4.0,
        }
    }
}

impl FromSource for ExplorerSettings {
    fn from_source(src: &SourceSettings) -> Self {
        let d = Self::default();
        Self {
            x:         src.f32("x").unwrap_or(d.x),
            y:         src.f32("y").unwrap_or(d.y),
            w:         src.f32("w").unwrap_or(d.w),
            min_width: src.f32("min_width").unwrap_or(d.min_width),
            max_width: src.f32("max_width").unwrap_or(d.max_width),

            project_root: d.project_root,
            tree_file:    src.str("tree_file").unwrap_or(d.tree_file),

            row_height: src.f32("row_height").unwrap_or(d.row_height),
            max_slots:  src.usize("max_slots").unwrap_or(d.max_slots),
            max_depth:  src.usize("max_depth").unwrap_or(d.max_depth),

            indent:   src.f32("indent").unwrap_or(d.indent),
            pad_left: src.f32("pad_left").unwrap_or(d.pad_left),

            arrow_pad:  src.f32("arrow_pad").unwrap_or(d.arrow_pad),
            arrow_size: src.f32("arrow_size").unwrap_or(d.arrow_size),
            chevron_w:  src.f32("chevron_w").unwrap_or(d.chevron_w),

            font_size: src.f32("font_size").unwrap_or(d.font_size),
            file_size: src.f32("file_size").unwrap_or(d.file_size),

            icon_size: src.f32("icon_size").unwrap_or(d.icon_size),
            icon_gap:  src.f32("icon_gap").unwrap_or(d.icon_gap),

            char_w_folder: src.f32("char_w_folder").unwrap_or(d.char_w_folder),
            char_w_file:   src.f32("char_w_file").unwrap_or(d.char_w_file),

            scroll_speed:     src.f32("scroll_speed").unwrap_or(d.scroll_speed),
            scroll_speed_max: src.f32("scroll_speed_max").unwrap_or(d.scroll_speed_max),
            scroll_friction:  src.f32("scroll_friction").unwrap_or(d.scroll_friction),

            color_bg:          src.str("color_bg").unwrap_or(d.color_bg),
            color_text:        src.str("color_text").unwrap_or(d.color_text),
            color_file:        src.str("color_file").unwrap_or(d.color_file),
            color_crumb:       src.str("color_crumb").unwrap_or(d.color_crumb),
            color_folder_icon: src.str("color_folder_icon").unwrap_or(d.color_folder_icon),
            color_guide:       src.str("color_guide").unwrap_or(d.color_guide),

            guide_width:  src.f32("guide_width").unwrap_or(d.guide_width),
            guide_radius: src.f32("guide_radius").unwrap_or(d.guide_radius),
        }
    }
}

impl ExplorerSettings {
    #[inline] pub fn effective_w(&self) -> f32 { self.w.clamp(self.min_width, self.max_width) }

    #[inline] pub fn bg(&self)          -> Color { parse_hex_color(&self.color_bg) }
    #[inline] pub fn text(&self)        -> Color { parse_hex_color(&self.color_text) }
    #[inline] pub fn file(&self)        -> Color { parse_hex_color(&self.color_file) }
    #[inline] pub fn crumb(&self)       -> Color { parse_hex_color(&self.color_crumb) }
    #[inline] pub fn folder_icon(&self) -> Color { parse_hex_color(&self.color_folder_icon) }
    #[inline] pub fn guide(&self)       -> Color { parse_hex_color(&self.color_guide) }
}