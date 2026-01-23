use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub(super) enum CompletionOutcome {
    /// No matches or no usable completion; caller should fall back to normal Tab behavior.
    Noop,
    /// Apply this new value to the input.
    Applied(String),
    /// Show a completion menu and let the user cycle candidates.
    Menu(PathCompletionState),
}

#[derive(Debug, Clone)]
pub(super) struct PathCompletionCandidate {
    pub(super) name: String,
    pub(super) display: String,
    pub(super) insert: String,
}

#[derive(Debug, Clone)]
pub(super) struct PathCompletionState {
    pub(super) original_value: String,
    pub(super) dir_prefix: String,
    pub(super) candidates: Vec<PathCompletionCandidate>,
    pub(super) selected: usize,
}

impl PathCompletionState {
    pub(super) fn select_next(&mut self) {
        if self.candidates.is_empty() {
            self.selected = 0;
            return;
        }
        self.selected = (self.selected + 1) % self.candidates.len();
    }

    pub(super) fn select_prev(&mut self) {
        if self.candidates.is_empty() {
            self.selected = 0;
            return;
        }
        self.selected = if self.selected == 0 {
            self.candidates.len() - 1
        } else {
            self.selected - 1
        };
    }

    pub(super) fn apply_selected(&self) -> String {
        if self.candidates.is_empty() {
            return self.original_value.clone();
        }
        format!(
            "{}{}",
            self.dir_prefix, self.candidates[self.selected].insert
        )
    }
}

pub(super) fn complete_path(value: &str) -> CompletionOutcome {
    let (dir_prefix, partial) = split_dir_prefix_and_partial(value);

    let lookup_dir = match dir_prefix.as_str() {
        "" => std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
        p if p.starts_with("~/") => {
            let Some(home) = dirs::home_dir() else {
                return CompletionOutcome::Noop;
            };
            home.join(p.trim_start_matches("~/"))
        }
        _ => PathBuf::from(dir_prefix.as_str()),
    };

    let candidates = match list_candidates(&lookup_dir, &partial) {
        Ok(c) => c,
        Err(_) => return CompletionOutcome::Noop,
    };

    if candidates.is_empty() {
        return CompletionOutcome::Noop;
    }

    if candidates.len() == 1 {
        let new_value = format!("{}{}", dir_prefix, candidates[0].insert);
        return CompletionOutcome::Applied(new_value);
    }

    let lcp = longest_common_prefix(candidates.iter().map(|c| c.name.as_str()));
    if lcp.len() > partial.len() {
        let new_value = format!("{}{}", dir_prefix, lcp);
        return CompletionOutcome::Applied(new_value);
    }

    CompletionOutcome::Menu(PathCompletionState {
        original_value: value.to_string(),
        dir_prefix,
        candidates,
        selected: 0,
    })
}

fn split_dir_prefix_and_partial(value: &str) -> (String, String) {
    if value.ends_with('/') {
        return (value.to_string(), String::new());
    }

    if let Some(idx) = value.rfind('/') {
        let (dir, rest) = value.split_at(idx + 1);
        (dir.to_string(), rest.to_string())
    } else {
        (String::new(), value.to_string())
    }
}

fn list_candidates(dir: &Path, partial: &str) -> anyhow::Result<Vec<PathCompletionCandidate>> {
    let mut out = Vec::new();

    for entry in fs::read_dir(dir)? {
        let entry = match entry {
            Ok(e) => e,
            Err(_) => continue,
        };

        let file_name = entry.file_name();
        let name = file_name.to_string_lossy().to_string();

        if name.starts_with('.') && !partial.starts_with('.') {
            continue;
        }
        if !name.starts_with(partial) {
            continue;
        }

        let is_dir = is_dir_entry(&entry);
        let display = if is_dir {
            format!("{name}/")
        } else {
            name.clone()
        };
        let insert = display.clone();

        out.push(PathCompletionCandidate {
            name,
            display,
            insert,
        });
    }

    out.sort_by(|a, b| a.display.cmp(&b.display));
    Ok(out)
}

fn is_dir_entry(entry: &fs::DirEntry) -> bool {
    match entry.file_type() {
        Ok(ft) if ft.is_dir() => true,
        Ok(ft) if ft.is_symlink() => entry.path().metadata().map(|m| m.is_dir()).unwrap_or(false),
        _ => false,
    }
}

fn longest_common_prefix<'a>(mut items: impl Iterator<Item = &'a str>) -> String {
    let Some(first) = items.next() else {
        return String::new();
    };

    let mut prefix = first.to_string();

    for item in items {
        let mut new_len = 0;
        for (a, b) in prefix.chars().zip(item.chars()) {
            if a != b {
                break;
            }
            new_len += a.len_utf8();
        }
        prefix.truncate(new_len);
        if prefix.is_empty() {
            break;
        }
    }

    prefix
}
