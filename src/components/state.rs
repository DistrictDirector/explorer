use std::path::{Path, PathBuf};

use crate::preferences::ExplorerSettings;
use crate::components::tree::{TreeNode, NodeKind};
use crate::components::row::Row;

pub struct ExplorerState {
    pub tree:                Vec<TreeNode>,
    pub rows:                Vec<Row>,
    pub scroll_y:            f32,
    pub scroll_max:          f32,
    pub scroll_velocity:     f32,   // px/tick — momentum carried between frames
    pub tree_needs_rebuild:  bool,
    pub scroll_needs_update: bool,
    pub hover_needs_refresh: bool,
    pub viewport_height:     f32,
    pub last_x:              f32,
    pub last_y:              f32,
    pub last_width:          f32,
    pub hovered_row:         Option<usize>,
    pub selected_path:       Option<Vec<usize>>,
    pub project_root:        String,
    pub connector_keys:      Vec<String>,
}

impl ExplorerState {
    pub fn from_tree(tree: Vec<TreeNode>, project_root: String) -> Self {
        let mut rows = vec![];
        Row::flatten(&tree, &[], &[], &mut rows);

        Self {
            tree,
            rows,
            scroll_y:            0.0,
            scroll_max:          0.0,
            scroll_velocity:     0.0,
            tree_needs_rebuild:  true,
            scroll_needs_update: true,
            hover_needs_refresh: false,
            viewport_height:     0.0,
            last_x:              f32::NAN,
            last_y:              f32::NAN,
            last_width:          f32::NAN,
            hovered_row:         None,
            selected_path:       None,
            project_root,
            connector_keys:      vec![],
        }
    }

    pub fn rebuild_rows(&mut self) {
        self.rows.clear();
        Row::flatten(&self.tree, &[], &[], &mut self.rows);
        self.tree_needs_rebuild = true;
    }

    pub fn rescan_from_disk(&mut self) {
        if self.project_root.is_empty() { return; }

        let root      = Path::new(&self.project_root);
        let root_name = root.file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| self.project_root.clone());

        let children = TreeNode::scan_directory(root, 1);
        self.tree = vec![TreeNode {
            name:  root_name,
            kind:  NodeKind::Folder { children, open: true },
            depth: 0,
        }];
        self.rebuild_rows();
    }

    pub fn is_row_selected(&self, row_index: usize) -> bool {
        self.selected_path.as_ref()
            .map_or(false, |path| self.rows[row_index].path == *path)
    }

    pub fn recalculate_scroll_max(&mut self, viewport_height: f32, row_height: f32) {
        let content_height = self.rows.len() as f32 * row_height;
        self.scroll_max = (content_height - viewport_height).max(0.0);
        self.scroll_y   = self.scroll_y.clamp(0.0, self.scroll_max);
    }

    /// Called from the scroll event handler.
    /// Adds `delta` to the scroll velocity; velocity is capped at `max_speed`.
    /// Actual position update happens in `tick_scroll` each frame.
    pub fn push_scroll(&mut self, delta: f32, max_speed: f32) {
        self.scroll_velocity = (self.scroll_velocity + delta).clamp(-max_speed, max_speed);
    }

    /// Called once per `on_update` tick.
    /// Applies velocity to `scroll_y`, decays velocity with friction, and
    /// returns `true` if the position actually moved (caller should reposition).
    pub fn tick_scroll(&mut self, friction: f32) -> bool {
        if self.scroll_velocity.abs() < 0.1 {
            self.scroll_velocity = 0.0;
            return false;
        }

        let previous  = self.scroll_y;
        self.scroll_y = (self.scroll_y + self.scroll_velocity).clamp(0.0, self.scroll_max);

        // Friction: multiply velocity each tick so it decays exponentially.
        self.scroll_velocity *= friction;

        // Stop at boundaries — kill velocity so it doesn't bounce.
        if self.scroll_y == 0.0 || self.scroll_y == self.scroll_max {
            self.scroll_velocity = 0.0;
        }

        (self.scroll_y - previous).abs() > 0.01
    }

    pub fn handle_hover(&mut self, mouse_x: f32, mouse_y: f32, settings: &ExplorerSettings) {
        let new_hovered = self.row_at_mouse(mouse_x, mouse_y, settings);
        if new_hovered != self.hovered_row {
            self.hovered_row         = new_hovered;
            self.hover_needs_refresh = true;
        }
    }

    pub fn handle_click(
        &mut self,
        mouse_x:  f32,
        mouse_y:  f32,
        settings: &ExplorerSettings,
    ) -> Option<String> {
        let index = self.row_at_mouse(mouse_x, mouse_y, settings)?;
        let row   = &self.rows[index];

        if row.is_folder {
            let path = row.path.clone();
            TreeNode::toggle(&mut self.tree, &path);
            self.rebuild_rows();
            None
        } else {
            self.selected_path       = Some(row.path.clone());
            self.hover_needs_refresh = true;
            Some(self.absolute_file_path(index))
        }
    }

    fn row_at_mouse(&self, mouse_x: f32, mouse_y: f32, settings: &ExplorerSettings) -> Option<usize> {
        let panel_left  = settings.x;
        let panel_right = settings.x + settings.effective_w();
        let panel_top   = settings.y;
        let panel_bot   = settings.y + self.viewport_height;

        let in_panel = mouse_x >= panel_left
            && mouse_x <= panel_right
            && mouse_y >= panel_top
            && mouse_y <= panel_bot;

        if !in_panel { return None; }

        let relative_y = (mouse_y - panel_top) + self.scroll_y;
        if relative_y < 0.0 { return None; }

        let index = (relative_y / settings.row_height).floor() as usize;
        if index < self.rows.len() { Some(index) } else { None }
    }

    fn absolute_file_path(&self, row_index: usize) -> String {
        let relative = self.rows[row_index].relative_path();

        if self.project_root.is_empty() {
            return relative;
        }

        let relative_path = Path::new(&relative);
        let without_root: PathBuf = relative_path.components().skip(1).collect();
        Path::new(&self.project_root)
            .join(without_root)
            .to_string_lossy()
            .to_string()
    }
}