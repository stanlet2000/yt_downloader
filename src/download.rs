use std::io::{self, BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};

pub fn download_audio(
    yt_dlp_path: &Path,
    url: &str,
    output_dir: Option<&str>,
    download_playlist: bool,
    mut on_line: impl FnMut(String),
) -> io::Result<()> {
    on_line(format!("Starting download for {}", url));
    // You might need ffmpeg installed on your system to convert to mp3.
    // If you don't have it, you can remove `--audio-format mp3` or fetch best m4a.
    // Extract the parent directory of yt-dlp to find ffmpeg
    let ffmpeg_dir = yt_dlp_path.parent().unwrap_or(Path::new("bin"));

    let mut cmd = Command::new(yt_dlp_path);
    cmd.arg("--ffmpeg-location")
        .arg(ffmpeg_dir)
        .arg("--extract-audio")
        .arg("--audio-format")
        .arg("mp3")
        .arg("--newline"); // Force printing progress on new lines

    if download_playlist {
        cmd.arg("--yes-playlist");
    } else {
        cmd.arg("--no-playlist");
    }

    if let Some(dir) = output_dir {
        cmd.arg("-P").arg(dir);
    }

    cmd.arg(url);
    cmd.stdout(Stdio::piped());
    cmd.stderr(Stdio::inherit());

    let mut child = cmd.spawn()?;

    if let Some(stdout) = child.stdout.take() {
        let reader = BufReader::new(stdout);
        for line in reader.lines() {
            if let Ok(line) = line {
                on_line(line);
            }
        }
    }

    let status = child.wait()?;

    if status.success() {
        on_line("Audio downloaded successfully.".to_string());
    } else {
        on_line(format!("Failed to download audio. Error code: {}", status));
    }
    Ok(())
}
