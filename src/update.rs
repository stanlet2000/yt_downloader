use std::env;
use std::fs::File;
use std::io;
use std::io::Write;
use std::path::Path;
use std::process::Command;
use tokio::task;

/// Check for yt-dlp update in the background.
pub async fn check_yt_dlp_update(yt_dlp_path: &Path) {
    let path = yt_dlp_path.to_path_buf();

    // Run yt-dlp -U in the background
    task::spawn_blocking(move || {
        let _ = Command::new(&path).arg("-U").output();
    });
}

fn get_latest_release(repo_owner: &str, repo_name: &str) -> anyhow::Result<serde_json::Value> {
    let url = format!(
        "https://api.github.com/repos/{}/{}/releases",
        repo_owner, repo_name
    );
    let client = reqwest::blocking::Client::builder()
        .user_agent("yt_downloader_updater")
        .build()?;

    let res: serde_json::Value = client.get(&url).send()?.error_for_status()?.json()?;

    let releases = res
        .as_array()
        .ok_or_else(|| anyhow::anyhow!("無效的 GitHub Releases 格式"))?;
    let latest = releases
        .first()
        .ok_or_else(|| anyhow::anyhow!("找不到任何發布版本"))?;

    Ok(latest.clone())
}

/// Check for main program updates and prompt the user.
pub async fn check_main_update(repo_owner: &str, repo_name: &str) {
    let repo_owner = repo_owner.to_string();
    let repo_name = repo_name.to_string();
    let current_version = env!("CARGO_PKG_VERSION").to_string();

    task::spawn_blocking(move || {
        if let Ok(release) = get_latest_release(&repo_owner, &repo_name) {
            if let Some(tag_name) = release["tag_name"].as_str() {
                let latest_version_str = tag_name.trim_start_matches('v');

                if let (Ok(current), Ok(latest)) = (
                    semver::Version::parse(&current_version),
                    semver::Version::parse(latest_version_str),
                ) {
                    if latest > current {
                        println!("\n=======================================================");
                        println!("✨ 發現新版本 v{}！(目前版本: v{})", latest, current);
                        println!("✨ 您可以執行 `yt_downloader.exe --update` 來升級程式");
                        println!("=======================================================\n");
                    }
                }
            }
        }
    });
}

/// Perform the actual manual update using self-replace
pub fn perform_manual_update(repo_owner: &str, repo_name: &str) -> anyhow::Result<()> {
    println!("正在檢查更新...");
    let current_version_str = env!("CARGO_PKG_VERSION");
    let release = get_latest_release(repo_owner, repo_name)?;

    let tag_name = release["tag_name"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("無效的發布標籤"))?;
    let latest_version_str = tag_name.trim_start_matches('v');

    let current = semver::Version::parse(current_version_str)?;
    let latest = semver::Version::parse(latest_version_str)?;

    if latest <= current {
        println!("目前已經是最新版本 (v{})！", current);
        return Ok(());
    }

    println!("發現新版本: v{} -> v{}", current, latest);

    // Find the yt_downloader.exe asset URL
    let assets = release["assets"]
        .as_array()
        .ok_or_else(|| anyhow::anyhow!("找不到最新版本的附件"))?;
    let mut download_url = None;

    for asset in assets {
        if let Some(name) = asset["name"].as_str() {
            if name == "yt_downloader.exe" {
                download_url = asset["browser_download_url"]
                    .as_str()
                    .map(|s| s.to_string());
                break;
            }
        }
    }

    let download_url = download_url
        .ok_or_else(|| anyhow::anyhow!("在最新版本中找不到 yt_downloader.exe 執行檔"))?;

    print!("是否要開始更新？ [y/N]: ");
    io::stdout().flush()?;
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;

    if !input.trim().eq_ignore_ascii_case("y") {
        println!("已經取消更新。");
        return Ok(());
    }

    println!("開始下載 v{} ...", latest);

    // Download to a temporary file
    let mut temp_path = env::current_exe()?;
    temp_path.set_extension("tmp"); // yt_downloader.tmp

    let response = ureq::get(&download_url).call()?;
    let mut dest = File::create(&temp_path)?;
    io::copy(&mut response.into_body().into_reader(), &mut dest)?;

    // Release the file handle before attempting to replace!
    drop(dest);

    println!("下載完成。正在替換核心檔案...");

    // Self-replace magic natively implemented in rust
    match self_replace::self_replace(&temp_path) {
        Ok(_) => {
            let _ = std::fs::remove_file(&temp_path); // Cleanup the temp file quietly
            println!("🎉 升級成功！您已經更新至 v{}！", latest);
        }
        Err(e) => {
            let _ = std::fs::remove_file(&temp_path);
            anyhow::bail!("替換核心檔案時發生錯誤: {}", e);
        }
    }

    Ok(())
}

pub fn update_yt_dlp_sync(yt_dlp_path: &Path) -> anyhow::Result<String> {
    let output = Command::new(yt_dlp_path).arg("-U").output()?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        anyhow::bail!(
            "yt-dlp 更新失敗: {}",
            String::from_utf8_lossy(&output.stderr)
        )
    }
}

pub fn update_app_non_interactive(repo_owner: &str, repo_name: &str) -> anyhow::Result<String> {
    let current_version_str = env!("CARGO_PKG_VERSION");
    let release = get_latest_release(repo_owner, repo_name)?;

    let tag_name = release["tag_name"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("無效的發布標籤"))?;
    let latest_version_str = tag_name.trim_start_matches('v');

    let current = semver::Version::parse(current_version_str)?;
    let latest = semver::Version::parse(latest_version_str)?;

    if latest <= current {
        return Ok(format!("目前已經是最新版本 (v{})！", current));
    }

    let assets = release["assets"]
        .as_array()
        .ok_or_else(|| anyhow::anyhow!("找不到最新版本的附件"))?;
    let mut download_url = None;

    for asset in assets {
        if let Some(name) = asset["name"].as_str() {
            if name == "yt_downloader.exe" {
                download_url = asset["browser_download_url"]
                    .as_str()
                    .map(|s| s.to_string());
                break;
            }
        }
    }

    let download_url = download_url
        .ok_or_else(|| anyhow::anyhow!("在最新版本中找不到 yt_downloader.exe 執行檔"))?;

    let mut temp_path = env::current_exe()?;
    temp_path.set_extension("tmp");

    let response = ureq::get(&download_url).call()?;
    let mut dest = File::create(&temp_path)?;
    io::copy(&mut response.into_body().into_reader(), &mut dest)?;

    drop(dest);

    match self_replace::self_replace(&temp_path) {
        Ok(_) => {
            let _ = std::fs::remove_file(&temp_path);
            Ok(format!(
                "🎉 升級成功！您已經更新至 v{}！請重新啟動程式。",
                latest
            ))
        }
        Err(e) => {
            let _ = std::fs::remove_file(&temp_path);
            anyhow::bail!("替換核心檔案時發生錯誤: {}", e);
        }
    }
}
