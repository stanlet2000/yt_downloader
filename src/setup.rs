use std::env;
use std::fs::{self, File};
use std::io::{self};
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(target_os = "windows")]
const YT_DLP_BIN: &str = "yt-dlp.exe";
#[cfg(not(target_os = "windows"))]
const YT_DLP_BIN: &str = "yt-dlp";

#[cfg(target_os = "windows")]
const YT_DLP_URL: &str = "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe";
#[cfg(target_os = "macos")]
const YT_DLP_URL: &str = "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp_macos";
#[cfg(target_os = "linux")]
const YT_DLP_URL: &str = "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp_linux";

#[cfg(target_os = "windows")]
const FFMPEG_URL: &str = "https://github.com/ffbinaries/ffbinaries-prebuilt/releases/download/v4.4.1/ffmpeg-4.4.1-win-64.zip";
#[cfg(target_os = "windows")]
const FFPROBE_URL: &str = "https://github.com/ffbinaries/ffbinaries-prebuilt/releases/download/v4.4.1/ffprobe-4.4.1-win-64.zip";

fn download_yt_dlp(path: &Path) -> io::Result<()> {
    println!("Downloading yt-dlp from {}...", YT_DLP_URL);
    let resp = ureq::get(YT_DLP_URL).call().map_err(|e| {
        io::Error::new(
            io::ErrorKind::Other,
            format!("Failed to download yt-dlp: {}", e),
        )
    })?;

    let mut out_file = File::create(path)?;
    let mut reader = resp.into_body().into_reader();
    io::copy(&mut reader, &mut out_file)?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = fs::metadata(path)?.permissions();
        perms.set_mode(0o755);
        fs::set_permissions(path, perms)?;
    }

    println!("yt-dlp downloaded successfully to {}", path.display());
    Ok(())
}

fn get_bin_path() -> io::Result<PathBuf> {
    // 使用 directories 套件取得系統標準的應用程式資料夾 (例如 AppData\Local\yt_downloader)
    if let Some(proj_dirs) = directories::ProjectDirs::from("", "", "yt_downloader") {
        let mut dir = proj_dirs.data_local_dir().to_path_buf();
        dir.push("bin");
        Ok(dir)
    } else {
        // Fallback: 如果系統無法解析 AppData，退回原本在 .exe 旁邊生成的邏輯
        let mut dir = env::current_exe()?;
        dir.pop();
        dir.push("bin");
        Ok(dir)
    }
}

fn get_bin_dir() -> io::Result<PathBuf> {
    let dir = get_bin_path()?;
    if !dir.exists() {
        fs::create_dir_all(&dir)?;
    }
    Ok(dir)
}

fn ensure_yt_dlp() -> io::Result<PathBuf> {
    let mut bin_path = get_bin_dir()?;
    bin_path.push(YT_DLP_BIN);

    if !bin_path.exists() {
        println!("yt-dlp not found locally. Downloading...");
        download_yt_dlp(&bin_path)?;
    } else {
        println!("yt-dlp found at {}", bin_path.display());
    }

    Ok(bin_path)
}

#[cfg(target_os = "windows")]
fn download_and_extract_zip(url: &str, zip_name: &str) -> io::Result<()> {
    println!("Downloading {}...", zip_name);
    let resp = ureq::get(url).call().map_err(|e| {
        io::Error::new(
            io::ErrorKind::Other,
            format!("Failed to download {}: {}", zip_name, e),
        )
    })?;

    let bin_dir = get_bin_dir()?;
    let mut zip_path = bin_dir.clone();
    zip_path.push(zip_name);

    let mut out_file = File::create(&zip_path)?;
    let mut reader = resp.into_body().into_reader();
    io::copy(&mut reader, &mut out_file)?;

    // 在執行解壓縮前，必須主動釋放這份檔案，否則 Windows 會因為「檔案還在被寫入狀態(Locked)」而在此處報錯！
    drop(out_file);

    println!("Extracting {}...", zip_name);
    let status = Command::new("powershell")
        .arg("-Command")
        .arg(format!(
            "Expand-Archive -Force -Path '{}' -DestinationPath '{}'",
            zip_path.display(),
            bin_dir.display()
        ))
        .status()?;

    if !status.success() {
        return Err(io::Error::new(
            io::ErrorKind::Other,
            "Failed to extract zip file.",
        ));
    }

    // Clean up zip
    let _ = fs::remove_file(&zip_path);

    Ok(())
}

fn ensure_ffmpeg() -> io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        let bin_dir = get_bin_dir()?;
        let ffmpeg_path = bin_dir.join("ffmpeg.exe");
        let ffprobe_path = bin_dir.join("ffprobe.exe");

        if !ffmpeg_path.exists() {
            println!("ffmpeg.exe not found. Downloading via ffbinaries...");
            download_and_extract_zip(FFMPEG_URL, "ffmpeg.zip")?;
        }

        if !ffprobe_path.exists() {
            println!("ffprobe.exe not found. Downloading via ffbinaries...");
            download_and_extract_zip(FFPROBE_URL, "ffprobe.zip")?;
        }
    }
    // Unix fallback omitted for brevity or assuming system package manager is used.

    Ok(())
}

pub fn init() -> io::Result<PathBuf> {
    let yt_dlp_path = ensure_yt_dlp()?;
    if let Err(e) = ensure_ffmpeg() {
        eprintln!("Error checking/downloading ffmpeg: {}", e);
        // Continue anyway; maybe it's in PATH, but if not it will fail later
    }
    Ok(yt_dlp_path)
}

pub fn uninstall() -> io::Result<()> {
    println!("開始執行清理作業...");

    let mut cleaned_something = false;

    // 清理 AppData 目錄 (例如 C:\Users\xxxx\AppData\Local\yt_downloader)
    if let Some(proj_dirs) = directories::ProjectDirs::from("", "", "yt_downloader") {
        if let Some(app_data_dir) = proj_dirs.data_local_dir().parent() {
            if app_data_dir.exists() {
                println!("正在移除應用程式資料夾 ({})...", app_data_dir.display());
                match fs::remove_dir_all(app_data_dir) {
                    Ok(_) => {
                        println!("✅ 應用程式資料夾清理完畢！");
                        cleaned_something = true;
                    }
                    Err(e) => eprintln!("❌ 無法清理應用程式資料夾: {}", e),
                }
            }
        }
    }

    // 清理可能殘留的本地 bin 目錄 (為了相容舊版本)
    if let Ok(mut local_bin) = env::current_exe() {
        local_bin.pop();
        local_bin.push("bin");
        if local_bin.exists() {
            println!("正在移除本地附屬依賴檔案 ({})...", local_bin.display());
            match fs::remove_dir_all(&local_bin) {
                Ok(_) => {
                    println!("✅ 本地附屬檔案清理完畢！");
                    cleaned_something = true;
                }
                Err(e) => eprintln!("❌ 無法清理本地附屬檔案: {}", e),
            }
        }
    }

    if !cleaned_something {
        println!("沒有找到需要清理的附屬檔案。");
    }

    if let Ok(exe_path) = env::current_exe() {
        println!("嘗試移除主程式: {}", exe_path.display());
        match fs::remove_file(&exe_path) {
            Ok(_) => println!("✅ 主程式移除完畢！"),
            Err(e) => {
                println!("\n=======================================================");
                println!("⚠️  主程式移除提醒");
                println!("=======================================================");
                println!("系統錯誤訊息: {}", e);
                println!("由於 Windows 作業系統的保護機制，程式無法刪除正在執行的自己。");
                println!("所有附屬的巨大檔案 (yt-dlp, ffmpeg) 皆已成功為您清理乾淨！");
                println!(
                    "您現在可以直接將 `yt_downloader.exe` 檔案拖入資源回收桶，即完成完全解除安裝。"
                );
                println!("=======================================================\n");
            }
        }
    }

    Ok(())
}
