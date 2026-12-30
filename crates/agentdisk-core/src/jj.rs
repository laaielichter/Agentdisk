//! Read-only Jujutsu (jj) workspace detection.
//!
//! The main workspace keeps the shared repository store in `.jj/repo/`.
//! A secondary workspace has `.jj/repo` as a file with the path to that store.
//! agentdisk lists jj workspaces but never plans them: jj saves the working
//! copy in a commit by itself, so "uncommitted work" is not something
//! agentdisk can check.

use crate::paths::canon;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Is the `jj` command available on this machine?
pub fn available() -> bool {
    Command::new("jj")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success())
}

#[derive(Debug, Clone, PartialEq)]
pub struct Workspace {
    /// The workspace root (the folder with `.jj`).
    pub path: PathBuf,
    /// The main workspace root (the repository), when it can be found.
    pub repo: Option<PathBuf>,
    /// True for the main workspace itself (`.jj/repo` is a folder).
    pub is_main: bool,
}

/// What is at `dir` when it is the root of a Jujutsu workspace?
pub fn workspace_at(dir: &Path) -> Option<Workspace> {
    let dot = dir.join(".jj");
    if !std::fs::symlink_metadata(&dot).is_ok_and(|m| m.is_dir()) {
        return None;
    }
    let store = dot.join("repo");
    let Ok(meta) = std::fs::symlink_metadata(&store) else {
        // A `.jj` folder without a repo pointer is still a workspace root.
        // It is listed and kept rather than guessed about.
        return Some(Workspace {
            path: dir.to_path_buf(),
            repo: None,
            is_main: false,
        });
    };
    if meta.is_dir() {
        return Some(Workspace {
            path: dir.to_path_buf(),
            repo: Some(dir.to_path_buf()),
            is_main: true,
        });
    }
    // Secondary workspace: `.jj/repo` is a file with the path to the store.
    // jj writes it relative to the `.jj` folder; a hand-made or older setup
    // may write it relative to the workspace root. Try both.
    let raw = std::fs::read_to_string(&store).unwrap_or_default();
    let raw = raw.trim();
    if raw.is_empty() {
        return Some(Workspace {
            path: dir.to_path_buf(),
            repo: None,
            is_main: false,
        });
    }
    let given = PathBuf::from(raw);
    let candidates = if given.is_absolute() {
        vec![given]
    } else {
        vec![dot.join(&given), dir.join(&given)]
    };
    let repo = candidates.into_iter().find_map(|c| {
        let c = canon(&c);
        if !c.exists() {
            return None;
        }
        // The store is <main>/.jj/repo, so the main workspace is two levels up.
        let main = c.parent()?.parent()?.to_path_buf();
        main.join(".jj").is_dir().then_some(main)
    });
    Some(Workspace {
        path: dir.to_path_buf(),
        repo,
        is_main: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::temp_dir;
    use std::fs;

    #[test]
    fn main_workspace_has_a_repo_folder() {
        let root = temp_dir("jj-main");
        fs::create_dir_all(root.join(".jj/repo")).unwrap();
        let ws = workspace_at(&root).unwrap();
        assert!(ws.is_main);
        assert_eq!(ws.repo.as_deref(), Some(root.as_path()));
        assert_eq!(ws.path, root);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn secondary_workspace_resolves_its_repository() {
        let root = temp_dir("jj-ws");
        let main = root.join("main");
        fs::create_dir_all(main.join(".jj/repo")).unwrap();
        let wt = root.join("wt");
        fs::create_dir_all(wt.join(".jj")).unwrap();
        // Relative to the `.jj` folder: wt/.jj/../../main/.jj/repo.
        fs::write(wt.join(".jj/repo"), "../../main/.jj/repo").unwrap();
        let ws = workspace_at(&wt).unwrap();
        assert!(!ws.is_main);
        assert_eq!(ws.repo, Some(canon(&main)));
        assert_eq!(ws.path, wt);

        // Relative to the workspace root also works: wt/../main/.jj/repo.
        let wt2 = root.join("wt2");
        fs::create_dir_all(wt2.join(".jj")).unwrap();
        fs::write(wt2.join(".jj/repo"), "../main/.jj/repo").unwrap();
        let ws2 = workspace_at(&wt2).unwrap();
        assert!(!ws2.is_main);
        assert_eq!(ws2.repo, Some(canon(&main)));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn missing_or_broken_pointer_is_still_a_workspace() {
        let root = temp_dir("jj-broken");
        let wt = root.join("wt");
        fs::create_dir_all(wt.join(".jj")).unwrap();
        let ws = workspace_at(&wt).unwrap();
        assert!(!ws.is_main && ws.repo.is_none());
        fs::write(wt.join(".jj/repo"), "../nowhere/.jj/repo").unwrap();
        let ws = workspace_at(&wt).unwrap();
        assert!(!ws.is_main && ws.repo.is_none());
        assert!(workspace_at(&root).is_none());
        fs::remove_dir_all(&root).unwrap();
    }
}
