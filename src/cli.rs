use clap::{Args, Parser, Subcommand};
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(
    name = "conchy-shot",
    version,
    about = "Modern Wayland screenshot & annotation tool with unified multi-monitor canvas for Conchy OS"
)]
pub struct Cli {
    /// Select a region interactively and print its geometry as `X,Y WxH` on stdout
    /// without saving to disk, copying to the clipboard, or sending notifications.
    /// Exits 0 on selection, 1 on cancellation.
    #[arg(long, global = true)]
    pub select: bool,

    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Open the interactive region selection UI (default when no command is given).
    Area(CaptureOptions),
    /// Capture a whole output directly.
    Screen(ScreenOptions),
    /// Print the resolved config path.
    ConfigPath,
    #[command(hide = true)]
    ClipboardServe,
}

#[derive(Debug, Clone, Args)]
pub struct CaptureOptions {
    /// Save to the configured screenshot path after copying to the clipboard.
    #[arg(long, default_value_t = true, action = clap::ArgAction::Set)]
    pub write_to_disk: bool,
    /// Include the pointer in the initial screenshot.
    #[arg(long, default_value_t = true, action = clap::ArgAction::Set)]
    pub show_pointer: bool,
    /// Override the output path for this capture.
    #[arg(long)]
    pub path: Option<PathBuf>,
    /// Force unified multi-monitor canvas spanning all displays.
    #[arg(long)]
    pub unified: bool,
    /// Force per-output isolation mode.
    #[arg(long)]
    pub per_output: bool,
    /// Portal mode (xdg-desktop-portal-conchy): write the selected area as PNG to this path only
    /// (no clipboard, no notification, no config path). Exit code 0 when saved, 1 when cancelled.
    #[arg(long, value_name = "PATH")]
    pub portal_output: Option<PathBuf>,
}

impl Default for CaptureOptions {
    fn default() -> Self {
        Self {
            write_to_disk: true,
            show_pointer: true,
            path: None,
            unified: false,
            per_output: false,
            portal_output: None,
        }
    }
}

#[derive(Debug, Clone, Args)]
pub struct ScreenOptions {
    #[command(flatten)]
    pub capture: CaptureOptions,
    /// Capture a specific output by name.
    #[arg(long)]
    pub output: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hidden_clipboard_subcommand() {
        let cli = Cli::parse_from(["conchy-shot", "clipboard-serve"]);
        assert!(matches!(cli.command, Some(Command::ClipboardServe)));
    }

    #[test]
    fn parses_portal_output() {
        let cli = Cli::parse_from(["conchy-shot", "area", "--portal-output", "/tmp/x.png"]);
        let Some(Command::Area(o)) = cli.command else {
            panic!("area expected")
        };
        assert_eq!(
            o.portal_output.as_deref(),
            Some(std::path::Path::new("/tmp/x.png"))
        );
    }

    #[test]
    fn default_is_none_for_interactive() {
        let cli = Cli::parse_from(["conchy-shot"]);
        assert!(cli.command.is_none());
        assert!(!cli.select);
    }

    #[test]
    fn parses_select_flag_top_level() {
        let cli = Cli::parse_from(["conchy-shot", "--select"]);
        assert!(cli.select);
        assert!(cli.command.is_none());
    }

    #[test]
    fn parses_select_flag_with_area_subcommand() {
        let cli = Cli::parse_from(["conchy-shot", "area", "--select", "--unified"]);
        assert!(cli.select);
        let Some(Command::Area(o)) = cli.command else {
            panic!("area expected")
        };
        assert!(o.unified);
    }
}
