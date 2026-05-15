// lib.rs — Public entry point. Assembles and mounts the explorer component.

pub mod preferences;
pub mod explorer;
pub mod components;

use flowmango::{Canvas, Context, LayerId, Scene};
use quartz::{Font, Shared};
use std::sync::Arc;

pub use crate::preferences::ExplorerSettings;
pub use crate::components::state::ExplorerState;

use crate::components::tree::{TreeNode, NodeKind, DEFAULT_TREE_JSON};
use crate::components::state::ExplorerState as State;
use crate::explorer::Explorer;

// ── Public API types ──────────────────────────────────────────────────────────

pub struct ExplorerComponent {
    pub settings: Shared<ExplorerSettings>,
    /// Reposition the panel: `resize(canvas, x, y, width, viewport_height)`.
    pub resize:   Box<dyn Fn(&mut Canvas, f32, f32, f32, f32)>,
}

// ── mount ─────────────────────────────────────────────────────────────────────

pub fn mount(
    _context:     &mut Context,
    scene:        &mut Scene,
    layer_id:     LayerId,
    font_bold:    Vec<u8>,
    font_reg:     Vec<u8>,
    font_icon:    Vec<u8>,
    settings:     Option<Shared<ExplorerSettings>>,
    on_file_open: Option<Box<dyn Fn(&str) + 'static>>,
) -> ExplorerComponent {
    let settings = settings.unwrap_or_else(|| Shared::new(ExplorerSettings::default()));

    let bold    = Arc::new(Font::from_bytes(&font_bold).expect("failed to load bold font"));
    let regular = Arc::new(Font::from_bytes(&font_reg).expect("failed to load regular font"));
    let icons   = Arc::new(Font::from_bytes(&font_icon).expect("failed to load icon font"));

    let canvas            = scene.get_layer_mut(layer_id).unwrap().canvas_mut();
    let (_vw, viewport_h) = canvas.canvas_size();

    let state = {
        let s = settings.get();
        let (tree, project_root) = build_initial_tree(&s);
        let state = Shared::new(State::from_tree(tree, project_root));
        {
            let mut st         = state.get_mut();
            st.viewport_height = viewport_h;
            st.recalculate_scroll_max(viewport_h, s.row_height);
        }
        state
    };

    Explorer::watch_source_file(canvas, settings.clone());
    create_background(canvas, &settings.get(), viewport_h);
    Explorer::rebuild_rows(canvas, &state, &settings.get(), &bold, &regular, &icons);

    register_event_handlers(
        canvas,
        state.clone(),
        settings.clone(),
        bold.clone(),
        regular.clone(),
        icons.clone(),
        on_file_open,
    );

    build_component(state, settings, bold, regular, icons)
}

// ── Background setup ──────────────────────────────────────────────────────────

fn create_background(canvas: &mut Canvas, settings: &ExplorerSettings, viewport_height: f32) {
    use flowmango::GameObject;
    use crate::components::row::solid_color_image;

    let width   = settings.effective_w();
    let mut obj = GameObject::build("explorer_bg")
        .position(settings.x, settings.y)
        .size(width, viewport_height)
        .tag("explorer_chrome")
        .finish();
    obj.set_image(solid_color_image(width, viewport_height, settings.bg()));
    canvas.add_game_object("explorer_bg".into(), obj);
}

// ── Event handler wiring ──────────────────────────────────────────────────────

fn register_event_handlers(
    canvas:       &mut Canvas,
    state:        Shared<State>,
    settings:     Shared<ExplorerSettings>,
    bold:         Arc<Font>,
    regular:      Arc<Font>,
    icons:        Arc<Font>,
    on_file_open: Option<Box<dyn Fn(&str) + 'static>>,
) {
    let file_open_cb: Shared<Option<Box<dyn Fn(&str)>>> = Shared::new(on_file_open);

    register_click_handler(canvas, state.clone(), settings.clone(), file_open_cb);
    register_hover_handler(canvas, state.clone(), settings.clone());
    register_scroll_handler(canvas, state.clone(), settings.clone());
    register_update_handler(canvas, state, settings, bold, regular, icons);
}

fn register_click_handler(
    canvas:       &mut Canvas,
    state:        Shared<State>,
    settings:     Shared<ExplorerSettings>,
    on_file_open: Shared<Option<Box<dyn Fn(&str)>>>,
) {
    canvas.on_mouse_press(move |_canvas, _button, (x, y)| {
        let opened = state.get_mut().handle_click(x, y, &settings.get());
        if let Some(path) = opened {
            if let Some(cb) = &*on_file_open.get() {
                cb(&path);
            }
        }
    });
}

fn register_hover_handler(
    canvas:   &mut Canvas,
    state:    Shared<State>,
    settings: Shared<ExplorerSettings>,
) {
    canvas.on_mouse_move(move |_canvas, (x, y)| {
        state.get_mut().handle_hover(x, y, &settings.get());
    });
}

fn register_scroll_handler(
    canvas:   &mut Canvas,
    state:    Shared<State>,
    settings: Shared<ExplorerSettings>,
) {
    canvas.on_mouse_scroll(move |canvas, (_dx, dy)| {
        let s     = settings.get();
        let mouse = canvas.mouse_position();

        let in_panel_x = mouse.map_or(false, |(mx, _)| {
            mx >= s.x && mx <= s.x + s.effective_w()
        });

        let (in_panel_y, viewport_h) = {
            let st = state.get();
            let in_y = mouse.map_or(false, |(_, my)| {
                my >= s.y && my <= s.y + st.viewport_height
            });
            (in_y, st.viewport_height)
        };

        if !in_panel_x || !in_panel_y { return; }

        state.get_mut().recalculate_scroll_max(viewport_h, s.row_height);

        // Push an impulse onto the scroll velocity.
        // scroll_speed scales the raw event delta; scroll_speed_max caps
        // the total accumulated velocity so a long fast swipe doesn't
        // overshoot absurdly.
        state.get_mut().push_scroll(dy * s.scroll_speed, s.scroll_speed_max);
    });
}

fn register_update_handler(
    canvas:   &mut Canvas,
    state:    Shared<State>,
    settings: Shared<ExplorerSettings>,
    bold:     Arc<Font>,
    regular:  Arc<Font>,
    icons:    Arc<Font>,
) {
    canvas.on_update(move |canvas| {
        let (_vw, viewport_h) = canvas.canvas_size();
        let s = settings.get();

        if settings.changed() {
            {
                let mut st             = state.get_mut();
                st.recalculate_scroll_max(viewport_h, s.row_height);
                st.tree_needs_rebuild  = true;
                st.scroll_needs_update = true;
            }
            Explorer::rebuild_background(canvas, &s, viewport_h);
        }

        let (tree_dirty, scroll_dirty, hover_dirty) = {
            let st = state.get();
            (st.tree_needs_rebuild, st.scroll_needs_update, st.hover_needs_refresh)
        };

        if tree_dirty {
            {
                let mut st             = state.get_mut();
                st.tree_needs_rebuild  = false;
                st.scroll_needs_update = true;
            }
            Explorer::rebuild_rows(canvas, &state, &s, &bold, &regular, &icons);
        }

        // Advance momentum scroll every tick.
        // tick_scroll returns true if scroll_y actually moved.
        let momentum_moved = state.get_mut().tick_scroll(s.scroll_friction);

        let scroll_dirty = scroll_dirty || state.get().scroll_needs_update || momentum_moved;

        if scroll_dirty {
            state.get_mut().scroll_needs_update = false;
            Explorer::reposition_rows(canvas, &state, &s);
        }

        if hover_dirty {
            state.get_mut().hover_needs_refresh = false;
            Explorer::recolor_files(canvas, &state, &regular, &s);
        }
    });
}

// ── Private helpers ───────────────────────────────────────────────────────────

fn build_initial_tree(settings: &ExplorerSettings) -> (Vec<TreeNode>, String) {
    if settings.project_root.is_empty() {
        return (TreeNode::parse(DEFAULT_TREE_JSON), String::new());
    }

    let root      = std::path::Path::new(&settings.project_root);
    let root_name = root.file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| settings.project_root.clone());

    let children = TreeNode::scan_directory(root, 1);
    let tree     = vec![TreeNode {
        name:  root_name,
        kind:  NodeKind::Folder { children, open: true },
        depth: 0,
    }];

    (tree, settings.project_root.clone())
}

fn build_component(
    state:    Shared<State>,
    settings: Shared<ExplorerSettings>,
    bold:     Arc<Font>,
    regular:  Arc<Font>,
    icons:    Arc<Font>,
) -> ExplorerComponent {
    let resize_state    = state.clone();
    let resize_settings = settings.clone();

    ExplorerComponent {
        settings,
        resize: Box::new(move |canvas, x, y, w, viewport_h| {
            {
                let mut s = resize_settings.get_mut();
                s.x = x;
                s.y = y;
                s.w = w;
            }
            let s = resize_settings.get();
            Explorer::do_resize(canvas, &resize_state, &s, viewport_h, &bold, &regular, &icons);
        }),
    }
}