//! Each hosted hint shown at most once per Claude Code session, remembered in a small
//! file per session under `<dataDir>/recall-seen/`, pruned after two days.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use crate::hosted_recall::Hint;

const MAX_HINTS: usize = 3;
const SEEN_KEEP: Duration = Duration::from_secs(2 * 24 * 3600);

fn seen_path(dir: &Path, session_id: &str) -> Option<PathBuf> {
    let safe: String = session_id.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').take(80).collect();
    (!safe.is_empty()).then(|| dir.join("recall-seen").join(safe))
}

/// Drop hints this session was already shown, keep at most MAX_HINTS, and remember them.
pub fn unseen(hints: Vec<Hint>, dir: Option<&Path>, session_id: Option<&str>) -> Vec<Hint> {
    let path = dir.zip(session_id).and_then(|(d, s)| seen_path(d, s));
    let seen = path.as_ref().and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
    let fresh: Vec<Hint> = hints.into_iter().filter(|h| !seen.lines().any(|l| l == h.id)).take(MAX_HINTS).collect();
    if let (Some(p), false) = (path, fresh.is_empty()) {
        if let Some(parent) = p.parent() {
            if !p.exists() {
                let _ = std::fs::create_dir_all(parent);
                prune(parent);
            }
        }
        let mut next = seen;
        for h in &fresh {
            next.push_str(&h.id);
            next.push('\n');
        }
        let _ = std::fs::write(&p, next);
    }
    fresh
}

/// Remove session files older than SEEN_KEEP; run only when a new session starts one.
fn prune(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let now = SystemTime::now();
    for e in entries.flatten() {
        let old = e.metadata().and_then(|m| m.modified()).ok().and_then(|t| now.duration_since(t).ok()).is_some_and(|age| age > SEEN_KEEP);
        if old {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hosted_recall::parse_hints;

    fn body() -> serde_json::Value {
        serde_json::json!({ "hints": [
            { "id": "A1", "title": "Staging watchdog", "kind": "insight" },
            { "id": "B2", "title": "", "kind": "decision" },
            { "id": "C3", "title": "Third", "kind": "insight" },
            { "id": "D4", "title": "Fourth", "kind": "insight" }
        ] })
    }

    #[test]
    fn a_session_sees_each_entry_once_and_the_next_best_fills_in() {
        let dir = std::env::temp_dir().join(format!("cv-seen-{}", std::process::id()));
        let first = unseen(parse_hints(&body()), Some(&dir), Some("s-1"));
        assert_eq!(first.iter().map(|h| h.id.as_str()).collect::<Vec<_>>(), ["A1", "B2", "C3"]);
        let second = unseen(parse_hints(&body()), Some(&dir), Some("s-1"));
        assert_eq!(second.iter().map(|h| h.id.as_str()).collect::<Vec<_>>(), ["D4"]);
        let other = unseen(parse_hints(&body()), Some(&dir), Some("s-2"));
        assert_eq!(other.len(), 3);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_session_id_cannot_climb_out_of_the_seen_folder() {
        let p = seen_path(Path::new("/d"), "../../etc/passwd").unwrap();
        assert_eq!(p, PathBuf::from("/d/recall-seen/etcpasswd"));
    }
}
