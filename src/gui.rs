use eframe::egui;
use std::sync::mpsc;

pub fn run_gui() -> anyhow::Result<()> {
    let img = image::load_from_memory(include_bytes!("../assets/icon.png"))
        .expect("Failed to load icon bytes")
        .into_rgba8();
    let (width, height) = img.dimensions();
    let icon_data = egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    };

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([600.0, 400.0])
            .with_min_inner_size([400.0, 300.0])
            .with_icon(icon_data),
        ..Default::default()
    };
    eframe::run_native(
        "YouTube Downloader",
        options,
        Box::new(|cc| Ok(Box::new(YtDownloaderApp::new(cc)))),
    )
    .map_err(|e| anyhow::anyhow!("Eframe error: {}", e))
}

struct YtDownloaderApp {
    url: String,
    download_dir: String,
    status_message: String,
    is_busy: bool,
    // Channel to receive updates from background threads
    rx: mpsc::Receiver<String>,
    tx: mpsc::Sender<String>,
}

impl YtDownloaderApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // Customize egui here with cc.egui_ctx.set_fonts and cc.egui_ctx.set_visuals
        let (tx, rx) = mpsc::channel();

        // Spawn background initiation thread
        let tx_clone = tx.clone();
        let ctx = cc.egui_ctx.clone();
        std::thread::spawn(move || {
            let _ = tx_clone.send("Checking dependencies...".to_string());
            ctx.request_repaint();
            match crate::setup::init() {
                Ok(_) => {
                    let _ = tx_clone.send("[DONE] Ready.".to_string());
                }
                Err(e) => {
                    let _ = tx_clone.send(format!("[ERROR] Setup: {}", e));
                }
            }
            ctx.request_repaint();
        });

        // Determine default download directory
        let default_dir = directories::UserDirs::new()
            .and_then(|user_dirs| {
                user_dirs
                    .download_dir()
                    .map(|p| p.to_string_lossy().into_owned())
            })
            .unwrap_or_else(|| "downloads".to_owned());

        Self {
            url: String::new(),
            download_dir: default_dir,
            status_message: "Starting up...".to_owned(),
            is_busy: true, // Lock UI while setting up
            rx,
            tx,
        }
    }
}

impl eframe::App for YtDownloaderApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Process messages from background
        while let Ok(msg) = self.rx.try_recv() {
            if let Some(stripped) = msg.strip_prefix("[DONE] ") {
                self.status_message = stripped.to_string();
                self.is_busy = false;
            } else if let Some(stripped) = msg.strip_prefix("[ERROR] ") {
                self.status_message = format!("Error: {}", stripped);
                self.is_busy = false;
            } else {
                self.status_message = msg;
            }
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("YouTube Audio Downloader");

            ui.add_space(10.0);

            ui.horizontal(|ui| {
                ui.label("YouTube URL:");
                ui.text_edit_singleline(&mut self.url);
            });

            ui.add_space(5.0);

            ui.horizontal(|ui| {
                ui.label("Download Destination:");
                ui.text_edit_singleline(&mut self.download_dir);
                if ui.button("Browse...").clicked() {
                    if let Some(path) = rfd::FileDialog::new().pick_folder() {
                        self.download_dir = path.display().to_string();
                    }
                }
            });

            ui.add_space(10.0);

            ui.separator();

            ui.add_space(10.0);

            ui.horizontal(|ui| {
                if ui
                    .add_enabled(!self.is_busy, egui::Button::new("Download Audio"))
                    .clicked()
                {
                    if self.url.is_empty() {
                        self.status_message = "Error: URL cannot be empty.".to_string();
                    } else {
                        self.is_busy = true;
                        self.status_message = "Starting download...".to_string();

                        // Start download in a background thread
                        let url = self.url.clone();
                        let dir = self.download_dir.clone();
                        let tx = self.tx.clone();
                        let ctx_clone = ctx.clone();

                        std::thread::spawn(move || {
                            let _ = tx.send("Initializing...".to_string());
                            ctx_clone.request_repaint();

                            // Initialize runtime for download logic which uses async tokio
                            let rt = match tokio::runtime::Runtime::new() {
                                Ok(rt) => rt,
                                Err(e) => {
                                    let _ = tx.send(format!("[ERROR] Runtime: {}", e));
                                    ctx_clone.request_repaint();
                                    return;
                                }
                            };

                            rt.block_on(async {
                                // Setup
                                let _ = tx.send("Checking setup and yt-dlp...".to_string());
                                ctx_clone.request_repaint();

                                let yt_dlp_path = match crate::setup::init() {
                                    Ok(path) => path,
                                    Err(e) => {
                                        let _ = tx.send(format!("[ERROR] Setup: {}", e));
                                        ctx_clone.request_repaint();
                                        return;
                                    }
                                };

                                // Check for updates in background
                                crate::update::check_yt_dlp_update(&yt_dlp_path).await;
                                crate::update::check_main_update(
                                    crate::REPO_OWNER,
                                    crate::REPO_NAME,
                                )
                                .await;

                                let _ = tx.send("Downloading audio...".to_string());
                                ctx_clone.request_repaint();

                                let output_dir_opt = if dir.is_empty() {
                                    None
                                } else {
                                    Some(dir.as_str())
                                };
                                match crate::download::download_audio(
                                    &yt_dlp_path,
                                    &url,
                                    output_dir_opt,
                                ) {
                                    Ok(_) => {
                                        let _ = tx.send("[DONE] Download complete.".to_string());
                                    }
                                    Err(e) => {
                                        let _ = tx.send(format!("[ERROR] Download: {}", e));
                                    }
                                }
                                ctx_clone.request_repaint();
                            });
                        });
                    }
                }
            });

            ui.add_space(10.0);
            ui.separator();
            ui.add_space(10.0);

            ui.horizontal(|ui| {
                if ui
                    .add_enabled(!self.is_busy, egui::Button::new("Update yt-dlp"))
                    .clicked()
                {
                    self.is_busy = true;
                    self.status_message = "Updating yt-dlp...".to_string();
                    let tx = self.tx.clone();
                    let ctx_clone = ctx.clone();
                    std::thread::spawn(move || {
                        let yt_dlp_path = match crate::setup::init() {
                            Ok(path) => path,
                            Err(e) => {
                                let _ = tx.send(format!("[ERROR] Init: {}", e));
                                ctx_clone.request_repaint();
                                return;
                            }
                        };
                        match crate::update::update_yt_dlp_sync(&yt_dlp_path) {
                            Ok(msg) => {
                                let _ = tx.send(format!("[DONE] yt-dlp updated: {}", msg.trim()));
                            }
                            Err(e) => {
                                let _ = tx.send(format!("[ERROR] Update: {}", e));
                            }
                        }
                        ctx_clone.request_repaint();
                    });
                }

                if ui
                    .add_enabled(!self.is_busy, egui::Button::new("Update App"))
                    .clicked()
                {
                    self.is_busy = true;
                    self.status_message = "Updating App...".to_string();
                    let tx = self.tx.clone();
                    let ctx_clone = ctx.clone();
                    std::thread::spawn(move || {
                        match crate::update::update_app_non_interactive(
                            crate::REPO_OWNER,
                            crate::REPO_NAME,
                        ) {
                            Ok(msg) => {
                                let _ = tx.send(format!("[DONE] {}", msg));
                            }
                            Err(e) => {
                                let _ = tx.send(format!("[ERROR] App Update: {}", e));
                            }
                        }
                        ctx_clone.request_repaint();
                    });
                }

                // Push the next button to the right
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let btn = egui::Button::new(
                        egui::RichText::new("Uninstall App").color(egui::Color32::WHITE),
                    )
                    .fill(egui::Color32::from_rgb(200, 50, 50));
                    // Double click required to avoid accidental uninstalls? Not strictly needed, but let's just make it a single click for now
                    if ui.add_enabled(!self.is_busy, btn).clicked() {
                        self.is_busy = true;
                        self.status_message = "Uninstalling Application...".to_string();
                        let tx = self.tx.clone();
                        let ctx_clone = ctx.clone();
                        std::thread::spawn(move || {
                            match crate::setup::uninstall() {
                                Ok(_) => {
                                    let _ = tx.send(
                                        "[DONE] Uninstalled successfully. Please close the app."
                                            .to_string(),
                                    );
                                }
                                Err(e) => {
                                    let _ = tx.send(format!("[ERROR] Uninstall: {}", e));
                                }
                            }
                            ctx_clone.request_repaint();
                        });
                    }
                });
            });

            ui.add_space(20.0);
            ui.label(format!("Status: {}", self.status_message));
        });
    }
}
