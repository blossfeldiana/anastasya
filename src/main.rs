use anime_game_core::genshin::prelude::DiffUpdate::SophonInstallerUpdate;
use anime_game_core::genshin::prelude::*;
use anime_game_core::prelude::*;
use anime_game_core::sophon::installer::Update;
use clap::Parser;
use color_eyre::eyre::eyre;
use indicatif::{ProgressBar, ProgressStyle};

use crate::args::CommandArgs;

mod args;

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;

    let mut args = CommandArgs::parse();

    if args.cache_path.is_none() {
        args.cache_path = dirs::cache_dir();
    }

    let game = Game::new(&args.install_path, GameEdition::Global);
    let diff = game.try_get_diff().map_err(|e| eyre!(e))?;

    let Some(total_download_size) = diff.downloaded_size() else {
        return Err(eyre!("Latest game version is already installed"));
    };

    let pb = ProgressBar::new(total_download_size);
    pb.set_style(ProgressStyle::with_template("{spinner:.green} [{elapsed_precise}] [{wide_bar:.cyan/blue}] {bytes}/{total_bytes} ({eta})").unwrap().progress_chars("#>-"));

    diff.install_to(&args.install_path, 8, move |update| {
        if let SophonInstallerUpdate(update) = update
            && let Update::DownloadingProgressBytes {
                downloaded_bytes, ..
            } = update
        {
            pb.inc(downloaded_bytes);
        }
    })?;

    Ok(())
}
