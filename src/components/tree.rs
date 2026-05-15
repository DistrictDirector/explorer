use std::path::Path;


pub const DEFAULT_TREE_JSON: &str = r#"{
  "my-project": {
    "type": "folder",
    "children": {
      "src": {
        "type": "folder",
        "children": {
          "main.rs":     { "type": "file" },
          "lib.rs":      { "type": "file" },
          "explorer.rs": { "type": "file" },
          "text.rs":     { "type": "file" },
          "utils": {
            "type": "folder",
            "children": {
              "color.rs":  { "type": "file" },
              "parser.rs": { "type": "file" }
            }
          }
        }
      },
      "resources": {
        "type": "folder",
        "children": {
          "cobalt.tmTheme":   { "type": "file" },
          "fa-solid-900.ttf": { "type": "file" },
          "config.json":      { "type": "file" }
        }
      },
      "Cargo.toml": { "type": "file" },
      "Cargo.lock": { "type": "file" },
      ".gitignore":  { "type": "file" },
      "README.md":   { "type": "file" }
    }
  }
}"#;

const IGNORED_DIRS: &[&str] = &[
    "target", "node_modules", ".git", ".svn", ".hg",
    "__pycache__", ".DS_Store",
];

const AUTO_OPEN_MAX_DEPTH: usize = 1;

#[derive(Clone, Debug)]
pub enum NodeKind {
    File,
    Folder { children: Vec<TreeNode>, open: bool },
}

#[derive(Clone, Debug)]
pub struct TreeNode {
    pub name:  String,
    pub kind:  NodeKind,
    pub depth: usize,
}

impl TreeNode {
    pub fn parse(json: &str) -> Vec<Self> {
        let trimmed = json.trim();
        if trimmed.starts_with('{') {
            Self::parse_children(trimmed, 0)
        } else {
            vec![]
        }
    }

    pub fn toggle(nodes: &mut Vec<Self>, path: &[usize]) {
        let Some((&head, tail)) = path.split_first() else { return };
        let Some(node) = nodes.get_mut(head) else { return };

        if tail.is_empty() {
            if let NodeKind::Folder { open, .. } = &mut node.kind {
                *open = !*open;
            }
        } else if let NodeKind::Folder { children, .. } = &mut node.kind {
            Self::toggle(children, tail);
        }
    }

    pub fn scan_directory(root: &Path, depth: usize) -> Vec<Self> {
        let mut entries = match std::fs::read_dir(root) {
            Ok(iter) => iter.filter_map(|r| r.ok()).collect::<Vec<_>>(),
            Err(_)   => return vec![],
        };
        entries.sort_by_key(|e| e.file_name());

        let mut nodes: Vec<Self> = entries
            .into_iter()
            .filter_map(|entry| Self::node_from_entry(&entry, depth))
            .collect();

        sort_nodes_folders_first(&mut nodes);
        nodes
    }
}

impl TreeNode {
    fn parse_children(json: &str, depth: usize) -> Vec<Self> {
        let inner = json.trim()
            .trim_start_matches('{')
            .trim_end_matches('}');

        let mut nodes = vec![];
        let mut remaining = inner.trim();

        while !remaining.is_empty() {
            let Some((key, value_start)) = read_next_key(remaining) else { break };
            let (value_block, after_value) = read_value(value_start);

            nodes.push(Self {
                name:  key.to_string(),
                kind:  Self::classify_node(value_block, depth + 1),
                depth,
            });

            remaining = after_value.trim_start_matches(',').trim();
        }

        sort_nodes_folders_first(&mut nodes);
        nodes
    }

    fn classify_node(block: &str, depth: usize) -> NodeKind {
        let trimmed = block.trim();
        if !trimmed.starts_with('{') {
            return NodeKind::File;
        }
        if trimmed.contains("\"folder\"") {
            let children = find_children_block(trimmed)
                .map(|s| Self::parse_children(s, depth))
                .unwrap_or_default();
            let open = depth <= AUTO_OPEN_MAX_DEPTH;
            NodeKind::Folder { children, open }
        } else {
            NodeKind::File
        }
    }
}

impl TreeNode {
    fn node_from_entry(entry: &std::fs::DirEntry, depth: usize) -> Option<Self> {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') { return None; }

        let meta = std::fs::metadata(entry.path()).ok()?;

        if meta.is_dir() {
            if IGNORED_DIRS.contains(&name.as_str()) { return None; }
            let children = Self::scan_directory(&entry.path(), depth + 1);
            let open = depth == 0;
            Some(Self { name, kind: NodeKind::Folder { children, open }, depth })
        } else {
            Some(Self { name, kind: NodeKind::File, depth })
        }
    }
}

fn read_next_key(s: &str) -> Option<(&str, &str)> {
    let quote_start = s.find('"')?;
    let after_open  = &s[quote_start + 1..];
    let quote_end   = after_open.find('"')?;
    let key         = &after_open[..quote_end];
    let after_key   = &after_open[quote_end + 1..];
    let colon       = after_key.find(':')?;
    let value_start = after_key[colon + 1..].trim_start();
    Some((key, value_start))
}

fn read_value(s: &str) -> (&str, &str) {
    let s = s.trim_start();
    if s.starts_with('{') {
        let block = balanced_braces(s);
        (block, &s[block.len()..])
    } else if s.starts_with('"') {
        let inner = &s[1..];
        let end   = inner.find('"').unwrap_or(inner.len());
        (&s[..end + 2], &inner[end + 1..])
    } else {
        let end = s.find(|c| c == ',' || c == '}').unwrap_or(s.len());
        (&s[..end], &s[end..])
    }
}

fn balanced_braces(s: &str) -> &str {
    let bytes = s.as_bytes();
    let (mut depth, mut in_string, mut escaped, mut end) = (0usize, false, false, 0usize);

    for (i, &byte) in bytes.iter().enumerate() {
        if escaped       { escaped = false; continue; }
        if byte == b'\\' && in_string { escaped = true; continue; }
        if byte == b'"'  { in_string = !in_string; continue; }
        if in_string     { continue; }

        match byte {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 { end = i + 1; break; }
            }
            _ => {}
        }
    }
    &s[..end]
}

fn find_children_block(block: &str) -> Option<&str> {
    let pos   = block.find("\"children\"")?;
    let after = block[pos + 10..].trim_start().trim_start_matches(':').trim_start();
    if after.starts_with('{') { Some(balanced_braces(after)) } else { None }
}

fn sort_nodes_folders_first(nodes: &mut Vec<TreeNode>) {
    nodes.sort_by(|a, b| {
        let a_is_folder = matches!(a.kind, NodeKind::Folder { .. });
        let b_is_folder = matches!(b.kind, NodeKind::Folder { .. });
        match (a_is_folder, b_is_folder) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _             => a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()),
        }
    });
}