use std::path::PathBuf;

use clap::Parser;
use clap::builder::Styles;
use clap::builder::styling::AnsiColor;

const ABOUT: &str = r#"Anastasya

Genhsin impact game resource downloader and updater."#;

const STYLES: Styles = Styles::styled()
    .usage(AnsiColor::Green.on_default())
    .literal(AnsiColor::Cyan.on_default())
    .valid(AnsiColor::Cyan.on_default());

#[derive(Parser, Debug)]
#[command(version, about = ABOUT, styles = STYLES)]
pub struct CommandArgs {
    /// Game Installation path
    #[arg(short, long)]
    pub install_path: String,

    /// Temporary download cache path
    #[arg(short, long)]
    pub cache_path: Option<PathBuf>,
}
