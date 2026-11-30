//! `context-vault hooks install|uninstall`: switch prompt recall on or off in Claude Code.
//!
//! Install adds one UserPromptSubmit hook running `<this binary> recall-hint` to
//! `~/.claude/settings.json` (or `$CLAUDE_CONFIG_DIR/settings.json`), keeping every
//! other setting and hook, and never adding it twice. With `--key-stdin` it also stores
//! a hosted vault key in `<dataDir>/hosted-key` (mode 0600) so recall asks the hosted
//! vault. Off until a user runs this.

use std::io::Read;
use std::path::PathBuf;

use anyhow::{Context, Result};
use serde_json::{json, Value};

use crate::claude_settings::{with_hook, without_hook, MARK};

use crate::hosted_recall;


fn settings_path() -> Result<PathBuf> {
    let dir = std::env::var_os("CLAUDE_CONFIG_DIR")
        .map(PathBuf::from)
        .or_else(|| dirs::home_dir().map(|h| h.join(".claude")))
        .context("no home directory")?;
    Ok(dir.join("settings.json"))
}

fn read_settings(path: &PathBuf) -> Result<Value> {
    match std::fs::read_to_string(path) {
        Ok(s) if !s.trim().is_empty() => serde_json::from_str(&s).with_context(|| format!("{} is not valid JSON; left as it is", path.display())),
        _ => Ok(json!({})),
    }
}

fn write_settings(path: &PathBuf, v: &Value) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("json.cv-tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(v)? + "\n")?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

fn store_key() -> Result<()> {
    let mut key = String::new();
    std::io::stdin().read_to_string(&mut key).context("reading the key from stdin")?;
    let key = key.lines().next().unwrap_or("").trim().to_string();
    anyhow::ensure!(!key.is_empty(), "no key on stdin");
    let path = hosted_recall::key_file().context("no data directory")?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&path, format!("{key}\n"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))?;
    }
    println!("Stored the hosted vault key in {} (readable only by you).", path.display());
    Ok(())
}

fn print_source() {
    match hosted_recall::configured() {
        Some(h) => println!("It asks the hosted vault at {} and adds up to 3 one-line hits, or nothing.", h.api_url),
        None => println!("No hosted key is set, so it searches the local vault. For hosted: `context-vault hooks install --key-stdin < keyfile`."),
    }
}

pub fn run_install(key_stdin: bool) -> Result<()> {
    if key_stdin {
        store_key()?;
    }
    let exe = std::env::current_exe().context("finding this binary")?;
    let command = format!("\"{}\" {MARK}", exe.display());
    let path = settings_path()?;
    let (settings, already) = with_hook(read_settings(&path)?, &command);
    if already {
        println!("Prompt recall is already on in {}.", path.display());
    } else {
        write_settings(&path, &settings)?;
        println!("Prompt recall is on: {} now runs `{command}` on each message.", path.display());
    }
    print_source();
    println!("Undo: context-vault hooks uninstall");
    Ok(())
}

pub fn run_uninstall() -> Result<()> {
    let path = settings_path()?;
    let (settings, removed) = without_hook(read_settings(&path)?);
    if removed {
        write_settings(&path, &settings)?;
        println!("Prompt recall is off: removed from {}.", path.display());
    } else {
        println!("Prompt recall was not on in {}.", path.display());
    }
    Ok(())
}
