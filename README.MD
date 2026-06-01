# Explorer

<p align="center">
  <img src="./resources/explorer.png" alt="Explorer" width="800"/>
</p>

<p align="center">
  A reusable file-explorer sidebar component for Quartz projects. Scrollable folder tree, click-to-expand, click-to-open, hover highlighting, and live hot-reload of settings — all in a single mountable component.
</p>

---

## What it is

Explorer is a self-contained Quartz component that renders a scrollable tree of folders and files. It scans a real project directory on startup and keeps a flattened display list in sync as folders are opened and closed. Clicking a file fires a callback you provide. Clicking a folder toggles it in place.

All row GameObjects are pooled and recycled — the component spawns only as many slots as it needs and repositions them on scroll rather than rebuilding the scene graph every tick.

---

## Usage

```rust
use explorer::{mount, ExplorerSettings};
use quartz::file_watcher::Shared;

let settings = Shared::new(ExplorerSettings {
    x:            0.0,
    y:            44.0,      // below topbar
    w:            320.0,
    project_root: "/path/to/project".to_string(),
    ..Default::default()
});

let ex = explorer::mount(
    ctx,
    scene,
    layer_id,
    font_bold_bytes,
    font_regular_bytes,
    font_fa_bytes,       // FontAwesome — used for chevron icons
    settings.clone(),
    move |path| {
        // called when the user clicks a file
        editor.open_file(&path);
    },
);
```

`mount` returns an `ExplorerComponent` handle. Keep it for the lifetime of the application.

---

## Resizing

`ExplorerComponent` exposes a `resize` closure that updates the panel bounds and triggers a full layout rebuild:

```rust
(ex.resize)(cv, new_x, new_y, new_w, new_h);
```

Call this from your layout update loop whenever the panel dimensions change. The component handles background resizing, row repositioning, and clip region updates automatically.

---

## Settings

`ExplorerSettings` controls layout, typography, colours, and scrolling. Because it implements `FromSource`, it can also hot-reload directly from your source file — see the Hot Reload section below.

```rust
let settings = Shared::new(ExplorerSettings {
    row_height:   52.0,
    indent:       32.0,      // pixels per depth level
    folder_label_font_size:    16.0,      // folder labels
    file_label_font_size:    13.0,      // file labels
    max_depth:    2,         // depth before breadcrumb prefix kicks in
    color_bg:     "#0d0d0d".to_string(),
    color_text:   "#ffffff".to_string(),
    color_file:   "#888888".to_string(),
    color_crumb:  "#555555".to_string(),
    scroll_speed: 1.0,
    min_width:    200.0,
    ..Default::default()
});
```

Changes to the `Shared<ExplorerSettings>` take effect on the next tick — the `on_update` handler checks `settings.changed()` and triggers the appropriate dirty flags.

---

## Project root

Set `project_root` to an absolute path and the component will scan the directory on startup, skipping hidden files and common build artefacts (`target`, `node_modules`, `.git`, and similar).

```rust
settings.get_mut().project_root = "/path/to/my/project".to_string();
```

If `project_root` is empty the component falls back to a built-in sample tree so the panel is never blank during development.

Folders are sorted before files alphabetically at every level. The tree is rescanned when `project_root` changes.

---

## Breadcrumbs

When a node is deeper than `max_depth`, its label is prefixed with a dimmed breadcrumb showing its ancestor path. This keeps deeply nested files readable without excessive indentation consuming the panel width.

```
src/logic/
  ↳ dim prefix:  "src / logic / "
  ↳ bright name: "editor_obj.rs"
```

Long labels are truncated with a `…` suffix to fit within the available panel width.

---

## Hot reload

Explorer watches `src/lib.rs` for changes and parses `ExplorerSettings` fields directly from source. Update a constant in your source file and the panel reflows within half a second — no restart required.

This uses Quartz's `watch_source` mechanism, which polls every 0.5 s and calls `FromSource::from_source` when the file modification time changes.

---

## Architecture

`mount` scans the project root, builds a `State`, constructs the background GameObject, spawns the initial set of row GameObjects, and registers three callbacks.

`on_mouse_press` toggles folders or fires the file-open callback. `on_mouse_scroll` applies momentum to the scroll offset. `on_update` drives everything else: processing settings changes, rebuilding the row object pool when the tree changes, repositioning rows after scroll, and recolouring file rows on hover.

All state lives in a `Shared<State>` inside the component. There are no canvas variables.
