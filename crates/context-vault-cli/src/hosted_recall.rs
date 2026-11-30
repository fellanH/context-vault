//! Hosted prompt recall: the `recall-hint` hook's path when a hosted vault key is set.
//!
//! One POST to `<api>/api/vault/recall`. The server applies its own cutoff, so an empty
//! list means nothing fits and the hook adds nothing. The call is capped at
//! `TIMEOUT_MS` so a slow or cold server costs the prompt at most that, and any failure
//! is silence. Each entry is shown once a session (recall_seen.rs).

use std::path::PathBuf;
use std::time::Duration;

use anyhow::{Context, Result};
use serde_json::Value;

pub const DEFAULT_API_URL: &str = "https://api.context-vault.com";
const TIMEOUT_MS: u64 = 1800;
/// Asked of the server beyond the 3 shown, so entries this session has seen can be skipped.
const ASK_HINTS: usize = 6;

pub struct Hosted {
    pub api_url: String,
    pub api_key: String,
}

/// `<dataDir>`: CONTEXT_VAULT_DATA_DIR, else CONTEXT_MCP_DATA_DIR, else ~/.context-mcp.
pub fn data_dir() -> Option<PathBuf> {
    std::env::var_os("CONTEXT_VAULT_DATA_DIR")
        .or_else(|| std::env::var_os("CONTEXT_MCP_DATA_DIR"))
        .map(PathBuf::from)
        .or_else(|| dirs::home_dir().map(|h| h.join(".context-mcp")))
}

pub fn key_file() -> Option<PathBuf> {
    data_dir().map(|d| d.join("hosted-key"))
}

/// The hosted vault to ask, if one is set: CONTEXT_VAULT_API_KEY, else the first line
/// of `<dataDir>/hosted-key`; the address is CONTEXT_VAULT_API_URL or the default.
pub fn configured() -> Option<Hosted> {
    let api_key = std::env::var("CONTEXT_VAULT_API_KEY")
        .ok()
        .or_else(|| std::fs::read_to_string(key_file()?).ok())
        .map(|k| k.lines().next().unwrap_or("").trim().to_string())
        .filter(|k| !k.is_empty())?;
    let api_url = std::env::var("CONTEXT_VAULT_API_URL")
        .ok()
        .filter(|u| !u.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_API_URL.to_string());
    Some(Hosted { api_url: api_url.trim_end_matches('/').to_string(), api_key })
}

pub struct Hint {
    pub id: String,
    pub title: String,
    pub kind: String,
}

/// Ask the hosted vault; hints come back best first, already cut by the server.
pub async fn fetch(hosted: &Hosted, prompt: &str) -> Result<Vec<Hint>> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_millis(TIMEOUT_MS))
        .build()
        .context("building http client")?;
    let res = client
        .post(format!("{}/api/vault/recall", hosted.api_url))
        .bearer_auth(&hosted.api_key)
        .json(&serde_json::json!({ "signal": prompt, "signal_type": "prompt", "max_hints": ASK_HINTS }))
        .send()
        .await
        .context("calling hosted recall")?;
    if !res.status().is_success() {
        anyhow::bail!("hosted recall answered {}", res.status());
    }
    let body: Value = res.json().await.context("reading hosted recall answer")?;
    Ok(parse_hints(&body))
}

pub fn parse_hints(body: &Value) -> Vec<Hint> {
    body.get("hints")
        .and_then(|h| h.as_array())
        .map(|hints| {
            hints
                .iter()
                .filter_map(|h| {
                    let id = h.get("id")?.as_str()?.to_string();
                    let title = h.get("title").and_then(|t| t.as_str()).unwrap_or("").trim().to_string();
                    let kind = h.get("kind").and_then(|k| k.as_str()).unwrap_or("entry").to_string();
                    Some(Hint { id, title: if title.is_empty() { "(untitled)".into() } else { title }, kind })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// One line per hint, with the id an agent opens it by.
pub fn format_hints(hints: &[Hint]) -> String {
    let mut out = String::from("From your Context Vault (entries that may bear on this message; open one with get_context and its id):");
    for h in hints {
        let title: String = h.title.chars().take(140).collect();
        out.push_str(&format!("\n- {title} ({}, {})", h.kind, h.id));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body() -> Value {
        serde_json::json!({ "hints": [
            { "id": "A1", "title": "Staging watchdog", "kind": "insight", "score": 0.84 },
            { "id": "B2", "title": "", "kind": "decision", "score": 0.7 },
            { "id": "C3", "title": "Third", "kind": "insight", "score": 0.66 },
            { "id": "D4", "title": "Fourth", "kind": "insight", "score": 0.61 }
        ], "count": 4 })
    }

    #[test]
    fn empty_answer_means_no_hints() {
        assert!(parse_hints(&serde_json::json!({ "hints": [], "count": 0 })).is_empty());
        assert!(parse_hints(&serde_json::json!({ "error": "Unauthorized" })).is_empty());
    }

    #[test]
    fn one_line_per_hint_with_its_id() {
        let text = format_hints(&parse_hints(&body())[..2]);
        assert!(text.contains("\n- Staging watchdog (insight, A1)"));
        assert!(text.contains("\n- (untitled) (decision, B2)"));
        assert_eq!(text.lines().count(), 3);
    }
}
