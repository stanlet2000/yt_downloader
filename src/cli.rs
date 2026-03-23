use crate::{download, setup, update};

pub async fn run_cli(args: Vec<String>) -> anyhow::Result<()> {
    // Check if the user wants to update the tool
    if args.len() >= 2 && args[1] == "--update" {
        return update::perform_manual_update(crate::REPO_OWNER, crate::REPO_NAME);
    }

    // Check if the user wants to uninstall the tool
    if args.len() >= 2 && (args[1] == "--uninstall" || args[1] == "--clean") {
        if let Err(e) = setup::uninstall() {
            eprintln!("解除安裝時發生錯誤: {}", e);
            std::process::exit(1);
        }
        return Ok(());
    }

    if args.len() < 2 {
        eprintln!("Usage: {} <youtube_url> [output_dir]", args[0]);
        println!("       {} --update", args[0]);
        println!("       {} --uninstall", args[0]);
        println!("\nThis tool dynamically checks for yt-dlp and downloads it if missing.");
        println!("It uses yt-dlp to download and convert the video to an mp3 audio file.");
        std::process::exit(1);
    }

    let url = &args[1];
    let output_dir = if args.len() >= 3 {
        Some(args[2].as_str())
    } else {
        None
    };

    let yt_dlp_path = match setup::init() {
        Ok(path) => path,
        Err(e) => {
            eprintln!("Error during setup: {}", e);
            std::process::exit(1);
        }
    };

    // Before starting the download, fire off background checks.
    update::check_yt_dlp_update(&yt_dlp_path).await;
    update::check_main_update(crate::REPO_OWNER, crate::REPO_NAME).await;

    if let Err(e) = download::download_audio(&yt_dlp_path, url, output_dir, false, |line| {
        println!("{}", line);
    }) {
        eprintln!("Error running yt-dlp: {}", e);
        std::process::exit(1);
    }

    Ok(())
}
