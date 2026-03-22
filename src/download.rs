use std::io;
use std::path::Path;
use std::process::Command;

pub fn download_audio(
    yt_dlp_path: &Path,
    url: &str,
    output_dir: Option<&str>,
    download_playlist: bool,
) -> io::Result<()> {
    println!("Starting download for {}", url);
    // You might need ffmpeg installed on your system to convert to mp3.
    // If you don't have it, you can remove `--audio-format mp3` or fetch best m4a.
    // Extract the parent directory of yt-dlp to find ffmpeg
    let ffmpeg_dir = yt_dlp_path.parent().unwrap_or(Path::new("bin"));

    let mut cmd = Command::new(yt_dlp_path);
    cmd.arg("--ffmpeg-location")
        .arg(ffmpeg_dir)
        .arg("--extract-audio")
        .arg("--audio-format")
        .arg("mp3");

    if download_playlist {
        cmd.arg("--yes-playlist");
    } else {
        cmd.arg("--no-playlist");
    }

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
