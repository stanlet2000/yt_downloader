use std::io;
use std::path::Path;
use std::process::Command;

pub fn download_audio(yt_dlp_path: &Path, url: &str, output_dir: Option<&str>) -> io::Result<()> {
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
