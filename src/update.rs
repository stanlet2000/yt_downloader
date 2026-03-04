use self_update::cargo_crate_version;
use std::path::Path;
use std::process::Command;
use tokio::task;

/// Check for yt-dlp update in the background.
pub async fn check_yt_dlp_update(yt_dlp_path: &Path) {
    let path = yt_dlp_path.to_path_buf();
    
    // Run yt-dlp -U in the background
    task::spawn_blocking(move || {
        // We don't want it to block or print too much, so we run it silently.
        // It takes a bit of time but it's okay since we let it run in the background.
        let _ = Command::new(&path)
            .arg("-U")
            .output(); // Capture output to avoid spamming the terminal
    });
}

/// Check for main program updates and prompt the user.
/// We don't automatically update to avoid locking issues, we just notify.
pub async fn check_main_update(repo_owner: &str, repo_name: &str) {
    let repo_owner = repo_owner.to_string();
    let repo_name = repo_name.to_string();

    task::spawn_blocking(move || {
        // We use self_update to check for the latest release
        let releases = self_update::backends::github::ReleaseList::configure()
            .repo_owner(&repo_owner)
            .repo_name(&repo_name)
            .build();

        match releases {
            Ok(list) => {
                if let Ok(releases) = list.fetch() {
                    if let Some(latest) = releases.first() {
                        let current_version = cargo_crate_version!();
                        
                        // Simple version check
                        if latest.version != current_version {
                            println!("\n=======================================================");
                            println!("✨ 發現新版本 v{}！(目前版本: v{})", latest.version, current_version);
                            println!("✨ 您可以執行 `yt_downloader.exe --update` 來升級程式");
                            println!("=======================================================\n");
                        }
                    }
                }
            },
            Err(_) => {
                // Ignore errors silently in the background
            }
        }
    });
}

/// Perform the actual manual update using self_update
pub fn perform_manual_update(repo_owner: &str, repo_name: &str) -> anyhow::Result<()> {
    println!("Checking for updates...");
    
    let status = self_update::backends::github::Update::configure()
        .repo_owner(repo_owner)
        .repo_name(repo_name)
        .bin_name("yt_downloader")
        .target("yt_downloader.exe")
        .show_download_progress(true)
        .current_version(cargo_crate_version!())
        .build()?
        .update()?;

    println!("Update status: `{}`!", status.version());
    Ok(())
}
