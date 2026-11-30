//! `context-vault hooks` subcommands.

use clap::Subcommand;

#[derive(Subcommand)]
pub enum HooksCommands {
    /// Add the UserPromptSubmit recall hook to ~/.claude/settings.json (never twice).
    Install {
        /// Also store a hosted vault API key read from stdin, so recall asks the hosted vault.
        #[arg(long)]
        key_stdin: bool,
    },
    /// Remove the recall hook; other hooks stay.
    Uninstall,
}
