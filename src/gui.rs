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

pub enum AppMessage {
    Log(String),
    Progress(f32, String),
    Done(String),
    Error(String),
}

struct YtDownloaderApp {
    url: String,
    download_dir: String,
    download_playlist: bool,
    status_message: String,
    progress: Option<f32>,
    download_detail: String,
    is_busy: bool,
    // Channel to receive updates from background threads
    rx: mpsc::Receiver<AppMessage>,
    tx: mpsc::Sender<AppMessage>,
}

impl YtDownloaderApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // 1. 設定中文字型
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert(
            "noto_tc".to_owned(),
            egui::FontData::from_static(include_bytes!("../assets/NotoSansTC-Regular.ttf")),
        );
        // 將中文字型標記為首選
        fonts
            .families
            .entry(egui::FontFamily::Proportional)
            .or_default()
            .insert(0, "noto_tc".to_owned());
        fonts
            .families
            .entry(egui::FontFamily::Monospace)
            .or_default()
            .insert(0, "noto_tc".to_owned());
        cc.egui_ctx.set_fonts(fonts);

        let (tx, rx) = mpsc::channel();

        // Spawn background initiation thread
        let tx_clone = tx.clone();
        let ctx = cc.egui_ctx.clone();
        std::thread::spawn(move || {
            let _ = tx_clone.send(AppMessage::Log("Checking dependencies...".to_string()));
            ctx.request_repaint();
            match crate::setup::init() {
                Ok(_) => {
                    let _ = tx_clone.send(AppMessage::Done("[DONE] Ready.".to_string()));
                }
                Err(e) => {
                    let _ = tx_clone.send(AppMessage::Error(format!("[ERROR] Setup: {}", e)));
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
            download_playlist: false,
            status_message: "Starting up...".to_owned(),
            progress: None,
            download_detail: String::new(),
            is_busy: true, // Lock UI while setting up
            rx,
            tx,
        }
    }

    /// 從背景執行緒接收訊息更新狀態
    fn process_messages(&mut self) {
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                AppMessage::Log(text) => {
                    self.status_message = text;
                }
                AppMessage::Progress(pct, detail) => {
                    self.progress = Some(pct);
                    self.download_detail = detail;
                }
                AppMessage::Done(text) => {
                    if let Some(stripped) = text.strip_prefix("[DONE] ") {
                        self.status_message = stripped.to_string();
                    } else {
                        self.status_message = text;
                    }
                    self.progress = None;
                    self.is_busy = false;
                }
                AppMessage::Error(text) => {
                    if let Some(stripped) = text.strip_prefix("[ERROR] ") {
                        self.status_message = format!("Error: {}", stripped);
                    } else {
                        self.status_message = format!("Error: {}", text);
                    }
                    self.progress = None;
                    self.is_busy = false;
                }
            }
        }
    }

    /// 通用的文字框右鍵選單邏輯
    fn render_text_context_menu(ui: &mut egui::Ui, text: &mut String) {
        if ui.button("剪下 (Cut)").clicked() {
            ui.output_mut(|o| o.copied_text = text.clone());
            text.clear();
            ui.close_menu();
        }
        if ui.button("複製 (Copy)").clicked() {
            ui.output_mut(|o| o.copied_text = text.clone());
            ui.close_menu();
        }
        if ui.button("貼上 (Paste)").clicked() {
            if let Ok(mut clipboard) = arboard::Clipboard::new() {
                if let Ok(clipboard_text) = clipboard.get_text() {
                    // 對於網址輸入，最直覺的方式是直接取代內容
                    *text = clipboard_text;
                }
            }
            ui.close_menu();
        }
        if ui.button("清除 (Clear)").clicked() {
            text.clear();
            ui.close_menu();
        }
    }

    /// 繪製輸入區塊 (URL與下載路徑)
    fn render_input_section(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("YouTube URL:");
            let response = ui.text_edit_singleline(&mut self.url);

            // 加入右鍵選單
            let url_ref = &mut self.url;
            response.context_menu(|ui| Self::render_text_context_menu(ui, url_ref));
        });

        ui.add_space(5.0);

        // 新增播放清單控制選項
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.download_playlist, "包含整個播放清單 (Download Playlist)");
            ui.label("ℹ")
                .on_hover_cursor(egui::CursorIcon::Help)
                .on_hover_text("若未勾選，預期會自動略過播放清單，僅下載連結內的主影片，以防止長時間大量下載。");
        });

        ui.add_space(5.0);

        ui.horizontal(|ui| {
            ui.label("下載目的地:");
            let response = ui.text_edit_singleline(&mut self.download_dir);

            // 下載路徑同樣加入右鍵選單
            let dir_ref = &mut self.download_dir;
            response.context_menu(|ui| Self::render_text_context_menu(ui, dir_ref));

            if ui.button("瀏覽...").clicked() {
                if let Some(path) = rfd::FileDialog::new().pick_folder() {
                    self.download_dir = path.display().to_string();
                }
            }
        });
    }

    /// 繪製下載按鈕及處理邏輯
    fn render_download_section(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.horizontal(|ui| {
            if ui
                .add_enabled(
                    !self.is_busy,
                    egui::Button::new("開始下載 (Download Audio)"),
                )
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
                    let download_playlist = self.download_playlist;
                    let tx = self.tx.clone();
                    let ctx_clone = ctx.clone();

                    std::thread::spawn(move || {
                        let _ = tx.send(AppMessage::Log("Initializing...".to_string()));
                        ctx_clone.request_repaint();

                        let rt = match tokio::runtime::Runtime::new() {
                            Ok(rt) => rt,
                            Err(e) => {
                                let _ =
                                    tx.send(AppMessage::Error(format!("[ERROR] Runtime: {}", e)));
                                ctx_clone.request_repaint();
                                return;
                            }
                        };

                        rt.block_on(async {
                            let _ = tx
                                .send(AppMessage::Log("Checking setup and yt-dlp...".to_string()));
                            ctx_clone.request_repaint();

                            let yt_dlp_path = match crate::setup::init() {
                                Ok(path) => path,
                                Err(e) => {
                                    let _ =
                                        tx.send(AppMessage::Error(format!("[ERROR] Setup: {}", e)));
                                    ctx_clone.request_repaint();
                                    return;
                                }
                            };

                            crate::update::check_yt_dlp_update(&yt_dlp_path).await;
                            crate::update::check_main_update(crate::REPO_OWNER, crate::REPO_NAME)
                                .await;

                            let _ = tx.send(AppMessage::Log("Downloading audio...".to_string()));
                            ctx_clone.request_repaint();

                            let output_dir_opt = if dir.is_empty() {
                                None
                            } else {
                                Some(dir.as_str())
                            };

                            let tx_progress = tx.clone();
                            let ctx_progress = ctx_clone.clone();
                            let on_line = move |line: String| {
                                if line.starts_with("[download]") && line.contains("%") {
                                    if let Some(percent_str) = line.split("%").next() {
                                        if let Some(num_str) = percent_str.split_whitespace().last()
                                        {
                                            if let Ok(percent) = num_str.parse::<f32>() {
                                                let _ = tx_progress.send(AppMessage::Progress(
                                                    percent / 100.0,
                                                    line.clone(),
                                                ));
                                                ctx_progress.request_repaint();
                                                return;
                                            }
                                        }
                                    }
                                }
                                let _ = tx_progress.send(AppMessage::Log(line));
                                ctx_progress.request_repaint();
                            };

                            match crate::download::download_audio(
                                &yt_dlp_path,
                                &url,
                                output_dir_opt,
                                download_playlist,
                                on_line,
                            ) {
                                Ok(_) => {
                                    let _ = tx.send(AppMessage::Done(
                                        "[DONE] Download complete.".to_string(),
                                    ));
                                }
                                Err(e) => {
                                    let _ = tx.send(AppMessage::Error(format!(
                                        "[ERROR] Download: {}",
                                        e
                                    )));
                                }
                            }
                            ctx_clone.request_repaint();
                        });
                    });
                }
            }
        });
    }

    /// 繪製更新系統按鈕區塊
    fn render_update_section(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.horizontal(|ui| {
            if ui
                .add_enabled(!self.is_busy, egui::Button::new("更新 yt-dlp"))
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
                            let _ = tx.send(AppMessage::Error(format!("[ERROR] Init: {}", e)));
                            ctx_clone.request_repaint();
                            return;
                        }
                    };
                    match crate::update::update_yt_dlp_sync(&yt_dlp_path) {
                        Ok(msg) => {
                            let _ = tx.send(AppMessage::Done(format!(
                                "[DONE] yt-dlp updated: {}",
                                msg.trim()
                            )));
                        }
                        Err(e) => {
                            let _ = tx.send(AppMessage::Error(format!("[ERROR] Update: {}", e)));
                        }
                    }
                    ctx_clone.request_repaint();
                });
            }

            if ui
                .add_enabled(!self.is_busy, egui::Button::new("更新主程式"))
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
                            let _ = tx.send(AppMessage::Done(format!("[DONE] {}", msg)));
                        }
                        Err(e) => {
                            let _ =
                                tx.send(AppMessage::Error(format!("[ERROR] App Update: {}", e)));
                        }
                    }
                    ctx_clone.request_repaint();
                });
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let btn = egui::Button::new(
                    egui::RichText::new("移除程式 (Uninstall)").color(egui::Color32::WHITE),
                )
                .fill(egui::Color32::from_rgb(200, 50, 50));

                if ui.add_enabled(!self.is_busy, btn).clicked() {
                    self.is_busy = true;
                    self.status_message = "Uninstalling Application...".to_string();
                    let tx = self.tx.clone();
                    let ctx_clone = ctx.clone();
                    std::thread::spawn(move || {
                        match crate::setup::uninstall() {
                            Ok(_) => {
                                let _ = tx.send(AppMessage::Done(
                                    "[DONE] Uninstalled successfully. Please close the app."
                                        .to_string(),
                                ));
                            }
                            Err(e) => {
                                let _ =
                                    tx.send(AppMessage::Error(format!("[ERROR] Uninstall: {}", e)));
                            }
                        }
                        ctx_clone.request_repaint();
                    });
                }
            });
        });
    }
}

impl eframe::App for YtDownloaderApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // 先處理來自背景的訊息
        self.process_messages();

        // 加入底部狀態與版本資訊面板
        egui::TopBottomPanel::bottom("footer").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(format!("狀態 (Status): {}", self.status_message));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(format!("v{}", env!("CARGO_PKG_VERSION")));
                });
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("YouTube Audio Downloader");
            ui.add_space(10.0);

            // 1. 繪製輸入與路徑選擇
            self.render_input_section(ui);

            ui.add_space(10.0);
            ui.separator();
            ui.add_space(10.0);

            // 2. 繪製下載控制區
            self.render_download_section(ui, ctx);

            // 繪製進度條 (如果有進度)
            if let Some(progress) = self.progress {
                ui.add_space(10.0);
                ui.add(
                    egui::ProgressBar::new(progress)
                        .text(&self.download_detail)
                        .animate(self.is_busy),
                );
            }

            ui.add_space(10.0);
            ui.separator();
            ui.add_space(10.0);

            // 3. 繪製更新系統按鈕
            self.render_update_section(ui, ctx);
        });
    }
}
