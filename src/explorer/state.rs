use crate::preferences::ExplorerSettings;
use crate::explorer::tree::{TreeNode, NodeKind};
use crate::explorer::row::Row;

pub struct State {
    pub tree:         Vec<TreeNode>,
    pub rows:         Vec<Row>,
    pub scroll_y:     f32,
    pub scroll_max:   f32,
    pub dirty_scroll: bool,
    pub dirty_tree:   bool,
    pub dirty_hover:  bool,
    pub last_vh:      f32,
    pub last_x:       f32,
    pub last_y:       f32,
    pub last_w:       f32,
    pub hovered:      Option<usize>,
    pub selected:     Option<Vec<usize>>,
    pub project_root: String,
}

impl State {
    pub fn from_tree(tree: Vec<TreeNode>, project_root: String) -> Self {
        let mut rows = vec![];
        Row::flatten(&tree, &[], &[], &mut rows);
        Self {
            tree, rows,
            scroll_y: 0.0, scroll_max: 0.0,
            dirty_scroll: true, dirty_tree: true, dirty_hover: false,
            last_vh: 0.0,
            last_x:  f32::NAN,
            last_y:  f32::NAN,
            last_w:  f32::NAN,
            hovered: None, selected: None,
            project_root,
        }
    }

    pub fn rebuild_rows(&mut self) {
        self.rows.clear();
        Row::flatten(&self.tree, &[], &[], &mut self.rows);
        self.dirty_tree = true;
    }

    pub fn rescan(&mut self) {
        if self.project_root.is_empty() { return; }
        let root = std::path::Path::new(&self.project_root);
        let root_name = root.file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| self.project_root.clone());
        let children = TreeNode::scan_directory(root, 1);
        self.tree = vec![TreeNode {
            name: root_name,
            kind: NodeKind::Folder { children, open: true },
            depth: 0,
        }];
        self.rebuild_rows();
    }

    pub fn is_selected(&self, row_index: usize) -> bool {
        match &self.selected {
            Some(path) => self.rows[row_index].path == *path,
            None => false,
        }
    }

    pub fn update_scroll_max(&mut self, vh: f32, row_height: f32) {
        let content_h = self.rows.len() as f32 * row_height;
        self.scroll_max = (content_h - vh).max(0.0);
        self.scroll_y = self.scroll_y.clamp(0.0, self.scroll_max);
    }

    pub fn scroll_by(&mut self, delta: f32, speed_max: f32) {
        let prev = self.scroll_y;
        self.scroll_y = (self.scroll_y + delta.clamp(-speed_max, speed_max))
            .clamp(0.0, self.scroll_max);
        if (self.scroll_y - prev).abs() > 0.01 { self.dirty_scroll = true; }
    }

    pub fn hover(&mut self, x: f32, y: f32, s: &ExplorerSettings) {
        let ex    = s.x;
        let right = ex + s.effective_w();
        let top   = s.y;
        let bot   = top + self.last_vh;
        let new = if x < ex || x > right || y < top || y > bot { None } else {
            let rel = (y - top) + self.scroll_y;
            if rel < 0.0 { None } else {
                let i = (rel / s.row_height).floor() as usize;
                if i < self.rows.len() { Some(i) } else { None }
            }
        };
        if new != self.hovered { self.hovered = new; self.dirty_hover = true; }
    }

    pub fn click(&mut self, x: f32, y: f32, s: &ExplorerSettings) -> Option<String> {
        let ex    = s.x;
        let right = ex + s.effective_w();
        let top   = s.y;
        let bot   = top + self.last_vh;
        if x < ex || x > right || y < top || y > bot { return None; }
        let rel = (y - top) + self.scroll_y;
        if rel < 0.0 { return None; }
        let idx = (rel / s.row_height).floor() as usize;
        if idx >= self.rows.len() { return None; }
        if self.rows[idx].is_folder {
            let p = self.rows[idx].path.clone();
            TreeNode::toggle(&mut self.tree, &p);
            self.rebuild_rows();
            None
        } else {
            self.selected = Some(self.rows[idx].path.clone());
            self.dirty_hover = true;
            let rel_path = self.rows[idx].full_path();
            if self.project_root.is_empty() {
                Some(rel_path)
            } else {
                let rel = std::path::Path::new(&rel_path);
                let mut components = rel.components();
                components.next();
                let without_root: std::path::PathBuf = components.collect();
                let abs = std::path::Path::new(&self.project_root).join(without_root);
                Some(abs.to_string_lossy().to_string())
            }
        }
    }
}