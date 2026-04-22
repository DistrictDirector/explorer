pub mod preferences;
pub mod explorer;
pub mod objects;
pub mod logic;

use flowmango::LayerId;
use flowmango::Canvas;
use ramp::prism;
use flowmango::Scene;
use quartz::{Font, Shared};
use std::sync::Arc;
use flowmango::Context;

pub use crate::preferences::ExplorerSettings;
pub use crate::explorer::state::State as ExplorerState;

use crate::explorer::tree::{TreeNode, NodeKind, DEFAULT_JSON};
use crate::explorer::state::State;
use crate::explorer::Explorer;

// ── ExplorerComponent ─────────────────────────────────────────────────────────

pub struct ExplorerComponent {
    pub settings: Shared<ExplorerSettings>,
    pub resize:   Box<dyn Fn(&mut Canvas, f32, f32, f32, f32)>,
}

// ── mount ─────────────────────────────────────────────────────────────────────

pub fn mount(
    _context:     &mut Context,
    scene:        &mut Scene,
    layer_id:     LayerId,
    font_bold:    Vec<u8>,
    font_reg:     Vec<u8>,
    font_fa:      Vec<u8>,
    settings:     Option<Shared<ExplorerSettings>>,
    on_file_open: Option<Box<dyn Fn(&str) + 'static>>,
) -> ExplorerComponent {
    let settings = settings.unwrap_or_else(|| Shared::new(ExplorerSettings::default()));

    let font_bold = Arc::new(Font::from_bytes(&font_bold).expect("bad bold font"));
    let font_reg  = Arc::new(Font::from_bytes(&font_reg).expect("bad regular font"));
    let font_fa   = Arc::new(Font::from_bytes(&font_fa).expect("bad fa font"));

    let cv        = scene.get_layer_mut(layer_id).unwrap().canvas_mut();
    let (_vw, vh) = cv.canvas_size();

    // Build initial tree
    let s = settings.get();
    let (tree, project_root) = if s.project_root.is_empty() {
        (TreeNode::parse(DEFAULT_JSON), String::new())
    } else {
        let root = std::path::Path::new(&s.project_root);
        let root_name = root.file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| s.project_root.clone());
        let children = TreeNode::scan_directory(root, 1);
        let tree = vec![TreeNode {
            name: root_name,
            kind: NodeKind::Folder { children, open: true },
            depth: 0,
        }];
        (tree, s.project_root.clone())
    };
    drop(s);

    let state = Shared::new(State::from_tree(tree, project_root));
    {
        let mut st = state.get_mut();
        let s = settings.get();
        st.last_vh = vh;
        st.update_scroll_max(vh, s.row_height);
    }

    // construct objects
    objects::explorer_obj::setup(cv, &settings.get(), vh);
    Explorer::create_row_objects(cv, &state, &settings.get(), &font_bold, &font_reg, &font_fa);
    Explorer::watch_source_file(cv, settings.clone());

    // register logic
    logic::explorer_obj::register(
        cv,
        state.clone(),
        settings.clone(),
        font_bold.clone(),
        font_reg.clone(),
        font_fa.clone(),
        on_file_open,
    );

    // resize closure
    let resize_state    = state.clone();
    let resize_settings = settings.clone();
    let (rfb, rfr, rfat) = (font_bold.clone(), font_reg.clone(), font_fa.clone());

    ExplorerComponent {
        settings,
        resize: Box::new(move |cv, x, y, w, vh| {
            {
                let mut s = resize_settings.get_mut();
                s.x = x;
                s.y = y;
                s.w = w;
            }
            let s = resize_settings.get();
            Explorer::do_resize(cv, &resize_state, &s, vh, &rfb, &rfr, &rfat);
        }),
    }
}