use quartz::{Color, FromSource, SourceSettings};

fn parse_color(hex: &str) -> Color {
    let s = hex.trim_start_matches('#');
    let v = u32::from_str_radix(s, 16).unwrap_or(0);
    Color(((v >> 16) & 0xFF) as u8, ((v >> 8) & 0xFF) as u8, (v & 0xFF) as u8, 255)
}

#[derive(Clone)]
pub struct ExplorerSettings {
    pub x:                f32,
    pub y:                f32,
    pub w:                f32,
    pub project_root:     String,
    pub row_height:       f32,
    pub indent:           f32,
    pub pad_left:         f32,
    pub arrow_pad:        f32,
    pub arrow_size:       f32,
    pub chevron_w:        f32,
    pub min_width:        f32,
    pub max_width:        f32,
    pub max_depth:        usize,
    pub font_size:        f32,
    pub file_size:        f32,
    pub char_w_folder:    f32,
    pub char_w_file:      f32,
    pub scroll_speed:     f32,
    pub scroll_speed_max: f32,
    pub color_bg:         String,
    pub color_text:       String,
    pub color_file:       String,
    pub color_crumb:      String,
    pub max_slots:        usize,
    pub tree_file:        String,
}

impl Default for ExplorerSettings {
    fn default() -> Self {
        Self {
            x:                0.0,
            y:                0.0,
            w:                300.0,
            project_root:     String::new(),
            row_height:       52.0,
            indent:           32.0,
            pad_left:         24.0,
            arrow_pad:        24.0,
            arrow_size:       14.0,
            chevron_w:        30.0,
            min_width:        200.0,
            max_width:        f32::INFINITY,
            max_depth:        2,
            font_size:        16.0,
            file_size:        13.0,
            char_w_folder:    10.8,
            char_w_file:      9.6,
            scroll_speed:     1.0,
            scroll_speed_max: 50.0,
            color_bg:    "#000000".into(),
            color_text:  "#ffffff".into(),
            color_file:  "#888888".into(),
            color_crumb: "#555555".into(),
            max_slots:   120,
            tree_file:   "tree.json".into(),
        }
    }
}

impl FromSource for ExplorerSettings {
    fn from_source(p: &SourceSettings) -> Self {
        let d = Self::default();
        Self {
            x:                p.f32("x").unwrap_or(d.x),
            y:                p.f32("y").unwrap_or(d.y),
            w:                p.f32("w").unwrap_or(d.w),
            project_root:     d.project_root,
            row_height:       p.f32("row_height").unwrap_or(d.row_height),
            indent:           p.f32("indent").unwrap_or(d.indent),
            pad_left:         p.f32("pad_left").unwrap_or(d.pad_left),
            arrow_pad:        p.f32("arrow_pad").unwrap_or(d.arrow_pad),
            arrow_size:       p.f32("arrow_size").unwrap_or(d.arrow_size),
            chevron_w:        p.f32("chevron_w").unwrap_or(d.chevron_w),
            min_width:        p.f32("min_width").unwrap_or(d.min_width),
            max_width:        p.f32("max_width").unwrap_or(d.max_width),
            max_depth:        p.usize("max_depth").unwrap_or(d.max_depth),
            font_size:        p.f32("font_size").unwrap_or(d.font_size),
            file_size:        p.f32("file_size").unwrap_or(d.file_size),
            char_w_folder:    p.f32("char_w_folder").unwrap_or(d.char_w_folder),
            char_w_file:      p.f32("char_w_file").unwrap_or(d.char_w_file),
            scroll_speed:     p.f32("scroll_speed").unwrap_or(d.scroll_speed),
            scroll_speed_max: p.f32("scroll_speed_max").unwrap_or(d.scroll_speed_max),
            color_bg:    p.str("color_bg").unwrap_or(d.color_bg),
            color_text:  p.str("color_text").unwrap_or(d.color_text),
            color_file:  p.str("color_file").unwrap_or(d.color_file),
            color_crumb: p.str("color_crumb").unwrap_or(d.color_crumb),
            max_slots:   p.usize("max_slots").unwrap_or(d.max_slots),
            tree_file:   p.str("tree_file").unwrap_or(d.tree_file),
        }
    }
}

impl ExplorerSettings {
    #[inline] pub fn effective_w(&self) -> f32 { self.w.clamp(self.min_width, self.max_width) }
    #[inline] pub fn bg(&self)    -> Color { parse_color(&self.color_bg)    }
    #[inline] pub fn text(&self)  -> Color { parse_color(&self.color_text)  }
    #[inline] pub fn file(&self)  -> Color { parse_color(&self.color_file)  }
    #[inline] pub fn crumb(&self) -> Color { parse_color(&self.color_crumb) }
}