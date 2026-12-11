//! The workbench model. It owns what the UI shows and is the only place that
//! calls the backend today; the frontend never touches a file itself.

use crate::theme::{Theme, ThemeMode};
use ide_vfs::{EntryKind, FileEntry};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolWindowSide {
    Left,
    Right,
    Bottom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolWindowId {
    Project,
    Commit,
    Database,
    Run,
    Debug,
    Terminal,
    Problems,
}

impl ToolWindowId {
    pub const ALL: [Self; 7] =
        [Self::Project, Self::Commit, Self::Database, Self::Run, Self::Debug, Self::Terminal, Self::Problems];

    pub fn label(self) -> &'static str {
        match self {
            Self::Project => "Project",
            Self::Commit => "Commit",
            Self::Database => "Database",
            Self::Run => "Run",
            Self::Debug => "Debug",
            Self::Terminal => "Terminal",
            Self::Problems => "Problems",
        }
    }

    pub fn side(self) -> ToolWindowSide {
        match self {
            Self::Project | Self::Commit => ToolWindowSide::Left,
            Self::Database => ToolWindowSide::Right,
            Self::Run | Self::Debug | Self::Terminal | Self::Problems => ToolWindowSide::Bottom,
        }
    }
}

#[derive(Clone, Debug)]
pub struct TreeNode {
    pub path: PathBuf,
    pub name: String,
    pub is_dir: bool,
    pub depth: usize,
    pub expanded: bool,
    pub ignored: bool,
    pub hidden: bool,
}

#[derive(Clone, Debug)]
pub struct OpenFile {
    pub path: PathBuf,
    pub name: String,
    pub text: String,
    pub truncated: bool,
}

pub const MAX_OPEN_CHARS: usize = 400_000;

pub struct Workbench {
    pub theme: Theme,
    pub root: PathBuf,
    pub project_name: String,
    pub nodes: Vec<TreeNode>,
    pub open_files: Vec<OpenFile>,
    pub active_file: Option<usize>,
    pub active_tool_window: Option<ToolWindowId>,
    pub visible: Vec<ToolWindowId>,
    pub message: Option<String>,
    pub search_open: bool,
}

impl Workbench {
    pub fn new(root: PathBuf) -> Self {
        let mode = match std::env::var("OPENIDEA_GPUI_THEME").as_deref() {
            Ok("light") => ThemeMode::Light,
            _ => ThemeMode::Dark,
        };
        let project_name =
            root.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| root.display().to_string());
        let mut workbench = Self {
            theme: Theme::for_mode(mode),
            root,
            project_name,
            nodes: Vec::new(),
            open_files: Vec::new(),
            active_file: None,
            active_tool_window: Some(ToolWindowId::Project),
            visible: vec![ToolWindowId::Project],
            message: None,
            search_open: false,
        };
        workbench.load_root();
        workbench
    }

    fn load_root(&mut self) {
        self.nodes.clear();
        match ide_vfs::read_dir(&self.root, &[]) {
            Ok(entries) => self.push_entries(entries, 0),
            Err(e) => self.message = Some(format!("Cannot read {}: {e}", self.root.display())),
        }
    }

    fn push_entries(&mut self, entries: Vec<FileEntry>, depth: usize) {
        for entry in entries {
            let is_dir =
                matches!(entry.kind, EntryKind::Dir | EntryKind::Symlink) && entry.target_kind != Some(EntryKind::File);
            self.nodes.push(TreeNode {
                path: entry.path.into_path_buf(),
                name: entry.name,
                is_dir: entry.kind == EntryKind::Dir || is_dir,
                depth,
                expanded: false,
                ignored: entry.ignored,
                hidden: entry.hidden,
            });
        }
    }

    pub fn activate_node(&mut self, index: usize) {
        let Some(node) = self.nodes.get(index) else {
            return;
        };
        let path = node.path.clone();
        let is_dir = node.is_dir;
        let depth = node.depth;
        let expanded = node.expanded;
        if self.active_tool_window != Some(ToolWindowId::Project) {
            self.show_tool_window(ToolWindowId::Project);
        }
        if is_dir {
            if expanded {
                self.nodes[index].expanded = false;
                let mut end = index + 1;
                while end < self.nodes.len() && self.nodes[end].depth > depth {
                    end += 1;
                }
                self.nodes.drain(index + 1..end);
            } else {
                match ide_vfs::read_dir(&path, &[]) {
                    Ok(entries) => {
                        self.nodes[index].expanded = true;
                        let mut children = Vec::with_capacity(entries.len());
                        for entry in entries {
                            let is_dir = matches!(entry.kind, EntryKind::Dir | EntryKind::Symlink)
                                && entry.target_kind != Some(EntryKind::File);
                            children.push(TreeNode {
                                path: entry.path.into_path_buf(),
                                name: entry.name,
                                is_dir: entry.kind == EntryKind::Dir || is_dir,
                                depth: depth + 1,
                                expanded: false,
                                ignored: entry.ignored,
                                hidden: entry.hidden,
                            });
                        }
                        self.nodes.splice(index + 1..index + 1, children);
                    }
                    Err(e) => self.message = Some(format!("Cannot read {}: {e}", path.display())),
                }
            }
        } else {
            self.open_file(path);
        }
    }

    pub fn open_file(&mut self, path: PathBuf) {
        if let Some(index) = self.open_files.iter().position(|f| f.path == path) {
            self.active_file = Some(index);
            return;
        }
        match ide_vfs::load_text(&path) {
            Ok(loaded) => {
                let mut text = loaded.text;
                let mut truncated = loaded.too_large || loaded.binary;
                if loaded.binary {
                    text = "Binary file — preview is not available in the native frontend yet.".to_string();
                } else if text.chars().count() > MAX_OPEN_CHARS {
                    let cut = text.char_indices().nth(MAX_OPEN_CHARS).map(|(i, _)| i).unwrap_or(text.len());
                    text.truncate(cut);
                    truncated = true;
                }
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| path.display().to_string());
                self.open_files.push(OpenFile { path, name, text, truncated });
                self.active_file = Some(self.open_files.len() - 1);
                self.message = None;
            }
            Err(e) => self.message = Some(format!("Cannot open {}: {e}", path.display())),
        }
    }

    pub fn close_active_tab(&mut self) {
        let Some(index) = self.active_file else {
            return;
        };
        self.open_files.remove(index);
        self.active_file = if self.open_files.is_empty() { None } else { Some(index.min(self.open_files.len() - 1)) };
    }

    pub fn next_tab(&mut self) {
        self.active_file = cycle(self.active_file, self.open_files.len(), 1);
    }

    pub fn previous_tab(&mut self) {
        self.active_file = cycle(self.active_file, self.open_files.len(), -1);
    }

    pub fn show_tool_window(&mut self, id: ToolWindowId) {
        if !self.is_visible(id) {
            self.visible.push(id);
        }
        self.active_tool_window = Some(id);
    }

    pub fn hide_tool_window(&mut self, id: ToolWindowId) {
        self.visible.retain(|v| *v != id);
        if self.active_tool_window == Some(id) {
            self.active_tool_window =
                self.visible.iter().copied().find(|v| v.side() == id.side()).or_else(|| self.visible.last().copied());
        }
    }

    pub fn toggle_tool_window(&mut self, id: ToolWindowId) {
        if self.is_active(id) { self.hide_tool_window(id) } else { self.show_tool_window(id) }
    }

    pub fn is_visible(&self, id: ToolWindowId) -> bool {
        self.visible.contains(&id)
    }

    pub fn is_active(&self, id: ToolWindowId) -> bool {
        self.active_tool_window == Some(id) && self.is_visible(id)
    }

    pub fn panel_for(&self, side: ToolWindowSide) -> Option<ToolWindowId> {
        let active = self.active_tool_window.filter(|id| id.side() == side && self.is_visible(*id));
        active.or_else(|| self.visible.iter().copied().find(|id| id.side() == side))
    }

    pub fn active_open_file(&self) -> Option<&OpenFile> {
        self.active_file.and_then(|i| self.open_files.get(i))
    }

    /// The language shown for the active editor, from its extension. Language
    /// detection itself stays in `ide-language`; this is the status bar's label
    /// until the editor asks a `Syntax`/server for the real one.
    pub fn active_language(&self) -> Option<&'static str> {
        let file = self.active_open_file()?;
        let extension = file.path.extension()?.to_str()?.to_ascii_lowercase();
        Some(match extension.as_str() {
            "rs" => "Rust",
            "ts" | "mts" | "cts" => "TypeScript",
            "tsx" => "TypeScript JSX",
            "js" | "mjs" | "cjs" => "JavaScript",
            "jsx" => "JavaScript JSX",
            "json" | "jsonc" => "JSON",
            "toml" => "TOML",
            "md" | "mdx" => "Markdown",
            "css" => "CSS",
            "html" | "htm" => "HTML",
            "py" => "Python",
            "java" => "Java",
            "kt" | "kts" => "Kotlin",
            "go" => "Go",
            "c" | "h" => "C",
            "cpp" | "cc" | "cxx" | "hpp" => "C++",
            "cs" => "C#",
            "rb" => "Ruby",
            "php" => "PHP",
            "sh" | "bash" | "zsh" => "Shell Script",
            "yml" | "yaml" => "YAML",
            "xml" => "XML",
            "sql" => "SQL",
            _ => "Plain Text",
        })
    }

    pub fn toggle_theme(&mut self) {
        self.theme = Theme::for_mode(self.theme.mode.toggled());
    }

    pub fn set_message(&mut self, message: impl Into<String>) {
        self.message = Some(message.into());
    }
}

/// Moves `current` through `len` slots by `delta`, wrapping in both directions.
/// An empty list has no active tab; a list with no current tab starts at 0.
fn cycle(current: Option<usize>, len: usize, delta: isize) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let Some(current) = current else {
        return Some(if delta >= 0 { 0 } else { len - 1 });
    };
    Some((current as isize + delta).rem_euclid(len as isize) as usize)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tool_windows_keep_their_sides() {
        assert_eq!(ToolWindowId::Project.side(), ToolWindowSide::Left);
        assert_eq!(ToolWindowId::Commit.side(), ToolWindowSide::Left);
        assert_eq!(ToolWindowId::Database.side(), ToolWindowSide::Right);
        for id in [ToolWindowId::Run, ToolWindowId::Debug, ToolWindowId::Terminal, ToolWindowId::Problems] {
            assert_eq!(id.side(), ToolWindowSide::Bottom);
        }
    }

    #[test]
    fn tabs_cycle_in_both_directions() {
        assert_eq!(cycle(None, 0, 1), None);
        assert_eq!(cycle(None, 3, 1), Some(0));
        assert_eq!(cycle(None, 3, -1), Some(2));
        assert_eq!(cycle(Some(0), 3, -1), Some(2));
        assert_eq!(cycle(Some(2), 3, 1), Some(0));
        assert_eq!(cycle(Some(1), 3, 1), Some(2));
    }

    #[test]
    fn tool_windows_toggle_and_keep_one_panel_per_side() {
        let root = std::env::temp_dir().join(format!("openidea-gpui-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let mut workbench = Workbench::new(root.clone());
        assert_eq!(workbench.active_tool_window, Some(ToolWindowId::Project));

        workbench.show_tool_window(ToolWindowId::Commit);
        assert!(workbench.is_visible(ToolWindowId::Commit));
        assert_eq!(workbench.panel_for(ToolWindowSide::Left), Some(ToolWindowId::Commit));

        workbench.hide_tool_window(ToolWindowId::Commit);
        assert_eq!(workbench.panel_for(ToolWindowSide::Left), Some(ToolWindowId::Project));

        workbench.toggle_tool_window(ToolWindowId::Project);
        assert!(!workbench.is_visible(ToolWindowId::Project));
        assert_eq!(workbench.panel_for(ToolWindowSide::Left), None);

        workbench.toggle_tool_window(ToolWindowId::Project);
        assert!(workbench.is_active(ToolWindowId::Project));
        std::fs::remove_dir_all(&root).ok();
    }
}
