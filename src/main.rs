use std::env;

mod setup;
mod update;
mod gui;
pub mod download;
pub mod cli;

pub const REPO_OWNER: &str = "stanlet2000";
pub const REPO_NAME: &str = "yt_downloader";

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = env::args().collect();
    
    if args.len() < 2 {
        gui::run_gui()?;
        return Ok(());
    }

    let rt = tokio::runtime::Runtime::new()?;
    rt.block_on(async {
        cli::run_cli(args).await
    })
}
