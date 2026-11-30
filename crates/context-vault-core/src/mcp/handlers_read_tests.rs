use super::handlers_read::{handle_get_context, handle_list_context};
use super::handlers_write::handle_save_context;
use crate::backends::{NoOpEmbedder, SqliteBackend};
use crate::engine::VaultEngine;
use serde_json::json;
use std::sync::Arc;

async fn engine(tmp: &tempfile::TempDir) -> Arc<dyn VaultEngine> {
    let vault_dir = tmp.path().join("vault");
    std::fs::create_dir_all(&vault_dir).unwrap();
    let e = SqliteBackend::new(tmp.path().join("vault.db").to_str().unwrap(), vault_dir.to_str().unwrap(), Arc::new(NoOpEmbedder)).unwrap();
    e.init().await.unwrap();
    Arc::new(e)
}

/// Card 18: get_context's advertised filters and output budget take effect.
#[tokio::test]
async fn get_context_applies_filters_and_budget() {
    let tmp = tempfile::tempdir().unwrap();
    let engine = engine(&tmp).await;
    for (kind, tag, body) in [
        ("decision", "infra", "widget decision about the rollout plan"),
        ("insight", "infra", "widget insight about caching layers"),
        ("insight", "ui", "widget insight about the button colours"),
    ] {
        handle_save_context(engine.clone(), &json!({"kind": kind, "title": "Widget", "body": body, "tags": [tag]})).await.unwrap();
    }

    let kind = handle_get_context(engine.clone(), &json!({"query": "widget", "kind": "insight"})).await.unwrap();
    assert!(kind.starts_with("## Results (2 matches)"), "{kind}");
    assert!(!kind.contains("rollout"));

    let tagged = handle_get_context(engine.clone(), &json!({"query": "widget", "kind": "insight", "tags": ["ui"]})).await.unwrap();
    assert!(tagged.starts_with("## Results (1 matches)") && tagged.contains("button"), "{tagged}");

    let cut = handle_get_context(engine.clone(), &json!({"query": "widget", "kind": "insight", "tags": ["ui"], "body_limit": 6})).await.unwrap();
    assert!(cut.contains("\n  widget\n") || cut.ends_with("\n  widget"), "{cut}");

    let budget = handle_get_context(engine.clone(), &json!({"query": "widget", "max_tokens": 1})).await.unwrap();
    assert_eq!(budget.matches("- **").count(), 1, "always shows at least one result: {budget}");
    assert!(budget.contains("2 more not shown: max_tokens reached"), "{budget}");

    let listed = handle_list_context(engine.clone(), &json!({"category": "nope"})).await.unwrap();
    assert!(listed.starts_with("No entries found"), "{listed}");
}

/// Card 30 (via 18): save_context's supersedes/expires_at/related_to are stored,
/// and supersedes marks the OLD entry, so search returns the replacement.
#[tokio::test]
async fn save_supersedes_hides_the_old_entry_not_the_new_one() {
    let tmp = tempfile::tempdir().unwrap();
    let engine = engine(&tmp).await;
    let id = |reply: String| reply.split('`').nth(1).unwrap().to_string();
    let old = id(handle_save_context(engine.clone(), &json!({"kind": "decision", "title": "Gadget plan", "body": "gadget ships in May"})).await.unwrap());
    let new = id(handle_save_context(engine.clone(), &json!({
        "kind": "decision", "title": "Gadget plan v2", "body": "gadget ships in June",
        "supersedes": [old], "related_to": [old], "expires_at": "2999-01-01T00:00:00Z"
    })).await.unwrap());

    let found = handle_get_context(engine.clone(), &json!({"query": "gadget"})).await.unwrap();
    assert!(found.contains(&new) && !found.contains(&old), "{found}");
    let all = handle_get_context(engine.clone(), &json!({"query": "gadget", "include_superseded": true})).await.unwrap();
    assert!(all.contains(&new) && all.contains(&old), "{all}");

    let stored = engine.get(&new).await.unwrap().unwrap();
    assert_eq!(stored.expires_at.as_deref(), Some("2999-01-01T00:00:00Z"));
    assert_eq!(stored.related_to, Some(vec![old.clone()]));
    assert_eq!(stored.superseded_by, None);
    assert_eq!(engine.get(&old).await.unwrap().unwrap().superseded_by, Some(new));
}

/// OPS-469: an agent's save names its writer even when the agent passes no source.
#[tokio::test]
async fn a_save_without_source_is_marked_as_an_agents() {
    let tmp = tempfile::tempdir().unwrap();
    let id = |reply: String| reply.split('`').nth(1).unwrap().to_string();
    let engine = engine(&tmp).await;
    let bare = id(handle_save_context(engine.clone(), &json!({"kind": "insight", "body": "no source given"})).await.unwrap());
    let named = id(handle_save_context(engine.clone(), &json!({"kind": "insight", "body": "named", "source": "traffic-run"})).await.unwrap());
    assert_eq!(engine.get(&bare).await.unwrap().unwrap().source.as_deref(), Some("agent"));
    assert_eq!(engine.get(&named).await.unwrap().unwrap().source.as_deref(), Some("traffic-run"));
}

/// OPS-473: the prompt hook's hints land in hint_log under its session, the MCP recall
/// tool (no session) logs nothing, and get_context logs what it returned in access_log,
/// so "hints shown, then read" is one join.
#[tokio::test]
async fn hints_shown_and_reads_are_logged() {
    let tmp = tempfile::tempdir().unwrap();
    let engine = engine(&tmp).await;
    handle_save_context(engine.clone(), &json!({"kind": "insight", "title": "Gadget rollout plan", "body": "gadget rollout notes"})).await.unwrap();

    crate::mcp::recall_in(engine.clone(), "gadget rollout plan for today", None, None, None, 3).await.unwrap();
    crate::mcp::recall_in(engine.clone(), "gadget rollout plan for today", None, None, Some("s-1"), 3).await.unwrap();
    handle_get_context(engine.clone(), &json!({"query": "gadget"})).await.unwrap();

    let db = rusqlite::Connection::open(tmp.path().join("vault.db")).unwrap();
    let opened: i64 = db.query_row(
        "SELECT count(*) FROM hint_log h JOIN access_log a ON a.entry_id = h.entry_id AND a.accessed_at >= h.shown_at
         WHERE h.session_id = 's-1'", [], |r| r.get(0)).unwrap();
    let shown: i64 = db.query_row("SELECT count(*) FROM hint_log", [], |r| r.get(0)).unwrap();
    assert_eq!((shown, opened), (1, 1));
}

/// OPS-527: a session is shown an entry once; another session sees it again.
#[tokio::test]
async fn a_session_is_shown_each_hint_once() {
    let tmp = tempfile::tempdir().unwrap();
    let engine = engine(&tmp).await;
    handle_save_context(engine.clone(), &json!({"kind": "insight", "title": "Widget launch plan", "body": "widget launch notes"})).await.unwrap();
    let ask = |s: &'static str| crate::mcp::recall_in(engine.clone(), "widget launch plan for today", None, None, Some(s), 1);
    assert!(ask("s-1").await.unwrap().contains("**Widget launch plan**"));
    // the same title saved again under another id is the same hint, and stays out
    handle_save_context(engine.clone(), &json!({"kind": "insight", "title": "Widget launch plan", "body": "widget launch notes, saved twice"})).await.unwrap();
    assert!(ask("s-1").await.unwrap().starts_with("No hints found"));
    // the next best fills the freed place
    handle_save_context(engine.clone(), &json!({"kind": "insight", "title": "Widget launch checklist", "body": "widget launch steps"})).await.unwrap();
    let next = ask("s-1").await.unwrap();
    assert!(next.contains("**Widget launch checklist**") && !next.contains("**Widget launch plan**"), "{next}");
    assert!(ask("s-2").await.unwrap().contains("**Widget launch plan**"));
    let db = rusqlite::Connection::open(tmp.path().join("vault.db")).unwrap();
    let repeats: i64 = db.query_row("SELECT count(*) FROM (SELECT 1 FROM hint_log GROUP BY session_id, entry_id HAVING count(*) > 1)", [], |r| r.get(0)).unwrap();
    assert_eq!(repeats, 0);
}
