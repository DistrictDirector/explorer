pub const DEFAULT_JSON: &str = r#"{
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
    pub fn parse(json: &str) -> Vec<TreeNode> {
        let j = json.trim();
        if j.starts_with('{') { TreeNode::parse_children(j, 0) } else { vec![] }
    }

    pub fn parse_children(json: &str, depth: usize) -> Vec<TreeNode> {
        let inner = json.trim().trim_start_matches('{').trim_end_matches('}');
        let mut nodes = vec![];
        let mut rem = inner.trim();
        while !rem.is_empty() {
            let Some(qs) = rem.find('"') else { break };
            let aq = &rem[qs + 1..];
            let Some(qe) = aq.find('"') else { break };
            let key = &aq[..qe];
            let ak = &aq[qe + 1..];
            let Some(co) = ak.find(':') else { break };
            let vs = ak[co + 1..].trim_start();
            let (vb, rest) = TreeNode::read_val(vs);
            nodes.push(TreeNode {
                name: key.to_string(),
                kind: TreeNode::classify(vb, depth + 1),
                depth,
            });
            rem = rest.trim_start_matches(',').trim();
        }
        nodes.sort_by(|a, b| {
            let af = matches!(a.kind, NodeKind::Folder { .. });
            let bf = matches!(b.kind, NodeKind::Folder { .. });
            match (af, bf) {
                (true, false) => std::cmp::Ordering::Less,
                (false, true) => std::cmp::Ordering::Greater,
                _ => a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()),
            }
        });
        nodes
    }

    fn classify(block: &str, depth: usize) -> NodeKind {
        let b = block.trim();
        if !b.starts_with('{') { return NodeKind::File; }
        if b.contains("\"folder\"") {
            let children = TreeNode::find_children_block(b)
                .map(|s| TreeNode::parse_children(s, depth))
                .unwrap_or_default();
            return NodeKind::Folder { children, open: depth <= 1 };
        }
        NodeKind::File
    }

    fn find_children_block(block: &str) -> Option<&str> {
        let p = block.find("\"children\"")?;
        let a = block[p + 10..].trim_start().trim_start_matches(':').trim_start();
        if a.starts_with('{') { Some(TreeNode::balanced(a)) } else { None }
    }

    pub fn balanced(s: &str) -> &str {
        let b = s.as_bytes();
        let (mut d, mut ins, mut esc, mut end) = (0usize, false, false, 0usize);
        for (i, &byte) in b.iter().enumerate() {
            if esc { esc = false; continue; }
            if byte == b'\\' && ins { esc = true; continue; }
            if byte == b'"' { ins = !ins; continue; }
            if ins { continue; }
            match byte {
                b'{' => d += 1,
                b'}' => { d -= 1; if d == 0 { end = i + 1; break; } }
                _ => {}
            }
        }
        &s[..end]
    }

    fn read_val(s: &str) -> (&str, &str) {
        let s = s.trim_start();
        if s.starts_with('{') {
            let b = TreeNode::balanced(s); (b, &s[b.len()..])
        } else if s.starts_with('"') {
            let a = &s[1..]; let e = a.find('"').unwrap_or(a.len()); (&s[..e + 2], &a[e + 1..])
        } else {
            let e = s.find(|c| c == ',' || c == '}').unwrap_or(s.len()); (&s[..e], &s[e..])
        }
    }

    pub fn toggle(nodes: &mut Vec<TreeNode>, path: &[usize]) {
        if path.is_empty() { return; }
        let i = path[0]; if i >= nodes.len() { return; }
        if path.len() == 1 {
            if let NodeKind::Folder { open, .. } = &mut nodes[i].kind { *open = !*open; }
        } else if let NodeKind::Folder { children, .. } = &mut nodes[i].kind {
            TreeNode::toggle(children, &path[1..]);
        }
    }

    pub fn scan_directory(root: &std::path::Path, depth: usize) -> Vec<TreeNode> {
        const SKIP_DIRS: &[&str] = &[
            "target", "node_modules", ".git", ".svn", ".hg",
            "__pycache__", ".DS_Store",
        ];

        let mut entries = match std::fs::read_dir(root) {
            Ok(e) => e.filter_map(|r| r.ok()).collect::<Vec<_>>(),
            Err(_) => return vec![],
        };
        entries.sort_by_key(|e| e.file_name());

        let mut nodes = vec![];
        for entry in entries {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') { continue; }
            let path = entry.path();
            let meta = match std::fs::metadata(&path) { Ok(m) => m, Err(_) => continue };
            if meta.is_dir() {
                if SKIP_DIRS.contains(&name.as_str()) { continue; }
                let children = TreeNode::scan_directory(&path, depth + 1);
                nodes.push(TreeNode {
                    name,
                    kind: NodeKind::Folder { children, open: depth == 0 },
                    depth,
                });
            } else {
                nodes.push(TreeNode { name, kind: NodeKind::File, depth });
            }
        }

        nodes.sort_by(|a, b| {
            let af = matches!(a.kind, NodeKind::Folder { .. });
            let bf = matches!(b.kind, NodeKind::Folder { .. });
            match (af, bf) {
                (true, false) => std::cmp::Ordering::Less,
                (false, true) => std::cmp::Ordering::Greater,
                _ => a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()),
            }
        });
        nodes
    }
}