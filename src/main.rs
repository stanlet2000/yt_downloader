use std::env;
use std::io::{self};
use std::path::Path;
use std::process::Command;

mod setup;
mod update;

const REPO_OWNER: &str = "stanlet2000";
const REPO_NAME: &str = "yt_downloader";

fn download_audio(yt_dlp_path: &Path, url: &str, output_dir: Option<&str>) -> io::Result<()> {
    println!("Starting download for {}", url);
    // You might need ffmpeg installed on your system to convert to mp3.
    // If you don't have it, you can remove `--audio-format mp3` or fetch best m4a.
    // Specify the ffmpeg location explicitly since we put it inside bin/
    let mut cmd = Command::new(yt_dlp_path);
    cmd.arg("--ffmpeg-location")
        .arg("bin")
        .arg("--extract-audio")
        .arg("--audio-format")
        .arg("mp3");

    if let Some(dir) = output_dir {
        cmd.arg("-P").arg(dir);
    }

    let status = cmd.arg(url).status()?;

    if status.success() {
        println!("Audio downloaded successfully.");
    } else {
        eprintln!("Failed to download audio. Error code: {}", status);
    }
    Ok(())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args: Vec<String> = env::args().collect();
    
    // Check if the user wants to update the tool
    if args.len() >= 2 && args[1] == "--update" {
        return update::perform_manual_update(REPO_OWNER, REPO_NAME);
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
    update::check_main_update(REPO_OWNER, REPO_NAME).await;

    if let Err(e) = download_audio(&yt_dlp_path, url, output_dir) {
        eprintln!("Error running yt-dlp: {}", e);
        std::process::exit(1);
    }

    Ok(())
}
