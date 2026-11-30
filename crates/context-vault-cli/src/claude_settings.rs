//! The recall hook's entry in Claude Code's settings.json: add it once, remove only it.

use serde_json::{json, Value};

pub const MARK: &str = "recall-hint";
const HOOK_TIMEOUT_S: u64 = 5;

fn is_ours(group: &Value) -> bool {
    group.get("hooks").and_then(|h| h.as_array()).is_some_and(|hooks| {
        hooks.iter().any(|h| h.get("command").and_then(|c| c.as_str()).is_some_and(|c| c.contains("context-vault") && c.contains(MARK)))
    })
}

/// Settings with our hook added once; true when it was already there.
pub fn with_hook(mut settings: Value, command: &str) -> (Value, bool) {
    if !settings.is_object() {
        settings = json!({});
    }
    let hooks = settings.as_object_mut().unwrap().entry("hooks").or_insert_with(|| json!({}));
    if !hooks.is_object() {
        *hooks = json!({});
    }
    let list = hooks.as_object_mut().unwrap().entry("UserPromptSubmit").or_insert_with(|| json!([]));
    if !list.is_array() {
        *list = json!([]);
    }
    let arr = list.as_array_mut().unwrap();
    if arr.iter().any(is_ours) {
        return (settings, true);
    }
    arr.push(json!({ "hooks": [{ "type": "command", "command": command, "timeout": HOOK_TIMEOUT_S }] }));
    (settings, false)
}

/// Settings with our hook removed; true when one was there.
pub fn without_hook(mut settings: Value) -> (Value, bool) {
    let Some(arr) = settings.pointer_mut("/hooks/UserPromptSubmit").and_then(|l| l.as_array_mut()) else {
        return (settings, false);
    };
    let before = arr.len();
    arr.retain(|g| !is_ours(g));
    let removed = arr.len() != before;
    (settings, removed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn install_keeps_other_hooks_and_never_adds_twice() {
        let start = json!({ "model": "x", "hooks": { "UserPromptSubmit": [{ "hooks": [{ "type": "command", "command": "other" }] }], "Stop": [] } });
        let (once, already) = with_hook(start, "\"/bin/context-vault\" recall-hint");
        assert!(!already);
        let (twice, already) = with_hook(once.clone(), "\"/bin/context-vault\" recall-hint");
        assert!(already);
        assert_eq!(once, twice);
        assert_eq!(twice["hooks"]["UserPromptSubmit"].as_array().unwrap().len(), 2);
        assert_eq!(twice["model"], "x");
        assert!(twice["hooks"]["Stop"].is_array());
    }

    #[test]
    fn uninstall_removes_only_ours() {
        let (on, _) = with_hook(json!({ "hooks": { "UserPromptSubmit": [{ "hooks": [{ "type": "command", "command": "other" }] }] } }), "context-vault recall-hint");
        let (off, removed) = without_hook(on);
        assert!(removed);
        assert_eq!(off["hooks"]["UserPromptSubmit"], json!([{ "hooks": [{ "type": "command", "command": "other" }] }]));
        let (_, again) = without_hook(off);
        assert!(!again);
    }

    #[test]
    fn install_on_empty_settings() {
        let (v, _) = with_hook(json!({}), "context-vault recall-hint");
        assert_eq!(v["hooks"]["UserPromptSubmit"][0]["hooks"][0]["timeout"], 5);
    }
}
