use std::env;
use std::io::{self};
use std::path::Path;
use std::process::Command;

mod setup;

fn download_audio(yt_dlp_path: &Path, url: &str) -> io::Result<()> {
    println!("Starting download for {}", url);
    // You might need ffmpeg installed on your system to convert to mp3.
    // If you don't have it, you can remove `--audio-format mp3` or fetch best m4a.
    let status = Command::new(yt_dlp_path)
        .arg("--extract-audio")
        .arg("--audio-format")
        .arg("mp3")
        .arg(url)
        .status()?;

    if status.success() {
        println!("Audio downloaded successfully.");
    } else {
        eprintln!("Failed to download audio. Error code: {}", status);
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <youtube_url>", args[0]);
        println!("\nThis tool dynamically checks for yt-dlp and downloads it if missing.");
        println!("It uses yt-dlp to download and convert the video to an mp3 audio file.");
        std::process::exit(1);
    }

    let url = &args[1];

    let yt_dlp_path = match setup::init() {
        Ok(path) => path,
        Err(e) => {
            eprintln!("Error during setup: {}", e);
            std::process::exit(1);
        }
    };

    if let Err(e) = download_audio(&yt_dlp_path, url) {
        eprintln!("Error running yt-dlp: {}", e);
        std::process::exit(1);
    }
}
