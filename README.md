# YT Downloader

A lightweight, self-contained YouTube audio downloader written in Rust.

**YT Downloader** simplifies the process of extracting high-quality audio (MP3) from YouTube videos. It fully automates the management of its core backend dependencies (`yt-dlp` and `ffmpeg`), meaning you don't need to manually install them or mess with system `PATH` variables.

With **version 1.0.0**, it features a modern and intuitive Graphical User Interface (GUI) powered by `egui`, while completely retaining its powerful Command-Line Interface (CLI) capabilities for advanced users and automation scripts.

---

## 🚀 Features

*   **Dual Interface**: Seamlessly switch between a user-friendly GUI and a headless CLI.
*   **Zero Dependencies Required**: Upon first execution, the application automatically fetches the latest localized, standalone versions of `yt-dlp` and `ffmpeg` directly into your OS application data folder (`AppData/Local`).
*   **Automatic OS Defaults**: Intelligently identifies and defaults to your operating system's native `Downloads` directory.
*   **Built-in Updaters**: Contains safe, non-interactive self-updaters for both the application itself and its `yt-dlp` backend plugin. Let the app manage its own maintenance.
*   **Clean Uninstallation**: Ships with a safe `--uninstall` routine to prune all generated dependency assets automatically and safely remove the execution environment.

## 🛠️ Installation

### From Pre-built Binaries (Recommended)
1. Download the latest `yt_downloader.exe` (Windows) from the [Releases](https://github.com/stanlet2000/yt_downloader/releases) page.
2. Place the executable anywhere on your system.
3. Simply double-click it to run! (The first execution will take a moment to dynamically fetch `yt-dlp` and `ffmpeg`).

### From Source
Make sure you have [Rust and Cargo](https://rustup.rs/) installed.
```bash
git clone https://github.com/stanlet2000/yt_downloader.git
cd yt_downloader
cargo build --release
```
The compiled executable will be located at `target/release/yt_downloader`.

---

## 💻 Usage

### Graphical User Interface (GUI)
Simply double-click the `yt_downloader` executable, or run it through the terminal with no arguments:
```bash
./yt_downloader
```
The GUI will launch, check dependencies securely in the background, and provide you with simple inputs to paste a YouTube URL and select a download location. It also features dedicated buttons to update both the Core App and `yt-dlp`.

### Command-Line Interface (CLI)
For users who prefer terminals or batch scripting, passing any argument will immediately jump start the tool in headless CLI mode:

**Basic Download**
Downloads a YouTube URL to your current directory:
```bash
./yt_downloader "https://www.youtube.com/watch?v=..."
```

**Download to Specific Directory**
```bash
./yt_downloader "https://www.youtube.com/watch?v=..." "C:\Music\Downloads"
```

**System Commands**
```bash
# Update the application to the latest GitHub release
./yt_downloader --update

# Safely prune all downloaded dependencies (yt-dlp, ffmpeg) and self-destruct
./yt_downloader --uninstall
```

## ⚙️ Architecture and Technology

*   **GUI Framework**: [`eframe`](https://docs.rs/eframe) / [`egui`](https://github.com/emilk/egui) for immediate-mode native GPU-accelerated rendering.
*   **Async Runtime**: [`tokio`](https://tokio.rs/) efficiently handles non-blocking downloads and HTTP stream tasks.
*   **HTTP Requests**: [`ureq`](https://docs.rs/ureq/) for lightweight, blocking HTTP dependency fetching during setup, and `reqwest` for complex GitHub API interaction.
*   **Self Updates**: [`self-replace`](https://docs.rs/self-replace/) reliably swaps executing binaries on Windows without native lock-exception errors.

## 🤝 Contributing
Contributions are welcome! Whether it’s fixing bugs, improving the code, or adding new features, feel free to open an issue or submit a pull request.

## 📄 License
This project is open-source and available under standard open source licensing.
