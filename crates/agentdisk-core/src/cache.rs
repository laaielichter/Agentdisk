//! Remembered measurements for finished dependency/build folders.
//!
//! The cache lives in agentdisk's own data folder, never in the folders it
//! measures. A remembered entry is only a hint for the read-only scan report;
//! cleanup planning and apply re-checks always measure again.

use crate::json::{self, Value};
use crate::paths;
use crate::size::Totals;
use crate::util;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

const SCHEMA_VERSION: u64 = 1;
const FILE_NAME: &str = "size-cache.json";
/// A build folder is only remembered after it has not changed for this long.
pub const MIN_IDLE_SECS: u64 = 3600;
const KEEP_DAYS: u64 = 30;
const MAX_ENTRIES: usize = 2000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub root_stamp: u64,
    pub measured_at: u64,
    pub totals: Totals,
}

#[derive(Debug, Default)]
pub struct Cache {
    pub(crate) entries: HashMap<String, Entry>,
}

pub fn cache_file() -> PathBuf {
    paths::data_dir().join(FILE_NAME)
}

fn root_mtime_secs(meta: &fs::Metadata) -> u64 {
    meta.modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Identifies the folder itself, not just its contents: mtime changes when
/// entries are added, removed or renamed. Deep edits are not visible here,
/// which is why reused entries are always reported as remembered.
fn root_stamp(meta: &fs::Metadata) -> u64 {
    let nanos = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let text = nanos.to_string();
    #[cfg(unix)]
    let text = {
        use std::os::unix::fs::MetadataExt;
        format!(
            "{text}|{}:{}:{}:{}",
            meta.dev(),
            meta.ino(),
            meta.ctime(),
            meta.ctime_nsec()
        )
    };
    util::fnv64(text.as_bytes())
}

fn folder_state(path: &Path) -> Option<(u64, u64)> {
    let meta = fs::symlink_metadata(path).ok()?;
    if meta.file_type().is_symlink() || !meta.is_dir() {
        return None;
    }
    Some((root_stamp(&meta), root_mtime_secs(&meta)))
}

fn totals_json(t: &Totals) -> Value {
    Value::obj(vec![
        ("files", t.files.into()),
        ("dirs", t.dirs.into()),
        ("links_skipped", t.links_skipped.into()),
        ("errors", t.errors.into()),
        ("logical_bytes", t.logical_bytes.into()),
        ("allocated_bytes", t.allocated_bytes.into()),
        ("reclaimable_bytes", t.reclaimable_bytes.into()),
        ("hardlinked_files", t.hardlinked_files.into()),
        ("newest_mtime", t.newest_mtime.into()),
    ])
}

fn u64_field(value: &Value, name: &str) -> Option<u64> {
    value.get(name).and_then(Value::as_u64)
}

fn totals_from_json(value: &Value) -> Option<Totals> {
    Some(Totals {
        files: u64_field(value, "files")?,
        dirs: u64_field(value, "dirs")?,
        links_skipped: u64_field(value, "links_skipped")?,
        errors: u64_field(value, "errors")?,
        logical_bytes: u64_field(value, "logical_bytes")?,
        allocated_bytes: u64_field(value, "allocated_bytes")?,
        reclaimable_bytes: u64_field(value, "reclaimable_bytes")?,
        hardlinked_files: u64_field(value, "hardlinked_files")?,
        newest_mtime: u64_field(value, "newest_mtime")?,
    })
}

fn entry_from_json(value: &Value) -> Option<Entry> {
    // Stored as hex text: a 64-bit stamp loses bits as a JSON number (f64).
    let root_stamp = match value.get("root_stamp")? {
        Value::Str(text) => u64::from_str_radix(text, 16).ok()?,
        other => other.as_u64()?,
    };
    Some(Entry {
        root_stamp,
        measured_at: u64_field(value, "measured_at")?,
        totals: totals_from_json(value.get("totals")?)?,
    })
}

fn entry_json(entry: &Entry) -> Value {
    Value::obj(vec![
        ("root_stamp", format!("{:016x}", entry.root_stamp).into()),
        ("measured_at", entry.measured_at.into()),
        ("totals", totals_json(&entry.totals)),
    ])
}

impl Cache {
    /// Read the cache if it exists and is valid; any error is an empty cache.
    pub fn load() -> Self {
        let Ok(contents) = fs::read_to_string(cache_file()) else {
            return Self::default();
        };
        let Ok(value) = json::parse(&contents) else {
            return Self::default();
        };
        if u64_field(&value, "schema_version") != Some(SCHEMA_VERSION) {
            return Self::default();
        }
        let Some(entries) = value.get("entries") else {
            return Self::default();
        };
        let mut cache = Self::default();
        if let Value::Obj(pairs) = entries {
            for (key, value) in pairs {
                if let Some(entry) = entry_from_json(value) {
                    cache.entries.insert(key.clone(), entry);
                }
            }
        }
        if cache.entries.len() > MAX_ENTRIES {
            let mut sorted: Vec<(String, Entry)> = cache.entries.into_iter().collect();
            sorted.sort_by_key(|(_, entry)| std::cmp::Reverse(entry.measured_at));
            sorted.truncate(MAX_ENTRIES);
            cache.entries = sorted.into_iter().collect();
        }
        cache
    }

    /// A usable remembered measurement for `path`, if its folder stamp matches.
    pub fn lookup(&self, key: &str, path: &Path) -> Option<&Entry> {
        let entry = self.entries.get(key)?;
        let (stamp, _) = folder_state(path)?;
        (entry.root_stamp == stamp).then_some(entry)
    }

    /// Remember a finished, error-free measurement. Active folders are skipped.
    pub fn remember(&mut self, key: String, path: &Path, totals: &Totals, now: u64) {
        if totals.errors > 0 || totals.newest_mtime == 0 {
            return;
        }
        let Some((stamp, root_mtime)) = folder_state(path) else {
            return;
        };
        if root_mtime == 0
            || now.saturating_sub(root_mtime) < MIN_IDLE_SECS
            || now.saturating_sub(totals.newest_mtime) < MIN_IDLE_SECS
        {
            return;
        }
        self.entries.insert(
            key,
            Entry {
                root_stamp: stamp,
                measured_at: now,
                totals: *totals,
            },
        );
    }

    pub fn forget(&mut self, key: &str) {
        self.entries.remove(key);
    }

    /// Write the cache atomically inside agentdisk's data folder. Errors are
    /// ignored so a read-only data folder never breaks a scan.
    pub fn save(&mut self, now: u64) {
        let oldest = now.saturating_sub(KEEP_DAYS * 86_400);
        self.entries.retain(|_, entry| entry.measured_at >= oldest);
        if self.entries.len() > MAX_ENTRIES {
            let mut sorted: Vec<(String, Entry)> = self.entries.drain().collect();
            sorted.sort_by_key(|(_, entry)| std::cmp::Reverse(entry.measured_at));
            sorted.truncate(MAX_ENTRIES);
            self.entries = sorted.into_iter().collect();
        }
        let path = cache_file();
        if self.entries.is_empty() {
            let _ = fs::remove_file(&path);
            return;
        }
        let entries: Vec<(String, Value)> = self
            .entries
            .iter()
            .map(|(key, entry)| (key.clone(), entry_json(entry)))
            .collect();
        let doc = Value::obj(vec![
            ("schema_version", SCHEMA_VERSION.into()),
            ("entries", Value::Obj(entries)),
        ]);
        let Some(parent) = path.parent() else {
            return;
        };
        if fs::create_dir_all(parent).is_err() {
            return;
        }
        let tmp = parent.join(format!(".{FILE_NAME}.{}.{}.tmp", std::process::id(), now));
        if fs::write(&tmp, doc.pretty()).is_err() {
            let _ = fs::remove_file(&tmp);
            return;
        }
        if fs::rename(&tmp, &path).is_err() {
            let _ = fs::remove_file(&tmp);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::temp_dir;

    fn old_time(secs: u64) -> std::time::SystemTime {
        UNIX_EPOCH + std::time::Duration::from_secs(secs)
    }

    fn set_mtime(path: &Path, secs: u64) {
        let time = old_time(secs);
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
            const FILE_WRITE_ATTRIBUTES: u32 = 0x0100;
            let file = fs::OpenOptions::new()
                .write(true)
                .access_mode(FILE_WRITE_ATTRIBUTES)
                .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
                .open(path)
                .unwrap();
            file.set_modified(time).unwrap();
        }
        #[cfg(not(windows))]
        {
            let file = fs::File::open(path).unwrap();
            file.set_modified(time).unwrap();
        }
    }

    #[test]
    fn entry_round_trips_through_json() {
        let totals = Totals {
            files: 3,
            logical_bytes: 99,
            allocated_bytes: 4096,
            reclaimable_bytes: 4096,
            newest_mtime: 1000,
            ..Totals::default()
        };
        let entry = Entry {
            root_stamp: 77,
            measured_at: 2000,
            totals,
        };
        let back = entry_from_json(&entry_json(&entry)).unwrap();
        assert_eq!(entry, back);
    }

    #[test]
    fn remember_requires_a_finished_error_free_folder() {
        let root = temp_dir("cache-remember");
        fs::write(root.join("file"), b"x").unwrap();
        let old = 1_700_000_000;
        set_mtime(&root.join("file"), old);
        set_mtime(&root, old);
        let totals = crate::size::measure(&root, 1).unwrap();
        let mut cache = Cache::default();
        cache.remember("k".into(), &root, &totals, old + 10);
        assert!(
            cache.entries.is_empty(),
            "recent folder must not be remembered"
        );
        cache.remember("k".into(), &root, &totals, old + MIN_IDLE_SECS + 1);
        assert!(cache.entries.contains_key("k"));
        let mut broken = totals;
        broken.errors = 1;
        cache.forget("k");
        cache.remember("k".into(), &root, &broken, old + MIN_IDLE_SECS + 1);
        assert!(cache.entries.is_empty(), "errors must not be remembered");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn lookup_rejects_a_changed_folder_stamp() {
        let root = temp_dir("cache-stamp");
        fs::write(root.join("file"), b"x").unwrap();
        let old = 1_700_000_000;
        set_mtime(&root.join("file"), old);
        set_mtime(&root, old);
        let totals = crate::size::measure(&root, 1).unwrap();
        let now = old + MIN_IDLE_SECS + 1;
        let mut cache = Cache::default();
        cache.remember("k".into(), &root, &totals, now);
        assert!(cache.lookup("k", &root).is_some());
        fs::write(root.join("new"), b"y").unwrap();
        assert!(
            cache.lookup("k", &root).is_none(),
            "new root entry must invalidate"
        );
        fs::remove_dir_all(root).unwrap();
    }
}
