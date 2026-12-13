<p align="center">
  <img src="assets/icon.png" alt="Cinder icon" width="120" height="120">
</p>

<h1 align="center">Cinder</h1>

<p align="center">
  <b>A native macOS storage cleaner that stays out of your way.</b><br>
  Inspect developer caches, AI models, build artifacts, Docker VMs, and large files.<br>
  Written from scratch in Rust with <code>egui</code> — no Electron, no JVM, no bloat.
</p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>100% Rust</h3>native binary (~10 MB)<br><sub>instant cold start</sub></td>
    <td align="center" width="25%"><h3>Safe Trash</h3>via <code>NSFileManager</code><br><sub>recoverable in ~/.Trash</sub></td>
    <td align="center" width="25%"><h3>10 Scanners</h3>dev, AI, apps &amp; system<br><sub>parallel in-memory scan</sub></td>
    <td align="center" width="25%"><h3>Zero Telemetry</h3>100% local-first<br><sub>no accounts, no cloud</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/k-wrk/Cinder/releases/latest"><img alt="Download for macOS" src="https://img.shields.io/badge/Download_for_macOS-8B008B?style=for-the-badge&logo=apple&logoColor=white"></a>
  <br><br>
  <a href="https://github.com/k-wrk/Cinder/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/k-wrk/Cinder?label=release&labelColor=19191F&color=8B008B"></a>
  <img alt="macOS Apple Silicon and Intel" src="https://img.shields.io/badge/macOS-Apple_Silicon_%7C_Intel-2C2C36?labelColor=19191F">
  <img alt="Built with Rust" src="https://img.shields.io/badge/Rust-egui_%2F_eframe-2C2C36?labelColor=19191F&logo=rust&logoColor=white">
  <a href="LICENSE"><img alt="License" src="https://img.shields.io/badge/license-PolyForm_Noncommercial-2C2C36?labelColor=19191F"></a>
</p>

<table>
  <tr>
    <td width="33%" valign="top">
      <b>Never freezes the window</b><br>
      Disk inspection, parallel category scanning, and item-by-item cleanup all run off the UI thread with live progress and instant filtering.
    </td>
    <td width="33%" valign="top">
      <b>Built for developers on macOS</b><br>
      Targets the real space hogs — Rust <code>target/</code>, <code>node_modules/</code>, Xcode, Gradle, Homebrew, Ollama &amp; Hugging Face models, Claude logs, and Docker images.
    </td>
    <td width="33%" valign="top">
      <b>Safe by default, yours forever</b><br>
      Deletes move silently to macOS Trash via <code>NSFileManager</code> (no Finder popup spam), with an optional one-click Empty Trash step when done.
    </td>
  </tr>
</table>

---

## Download & Installation

### 1. Download from GitHub Releases (`.dmg`) — Recommended

Each release ships a **Universal macOS installer** (runs natively on both Apple Silicon and Intel Macs) alongside its SHA-256 checksum:

1. Open the [**Latest Release**](https://github.com/k-wrk/Cinder/releases/latest) page on GitHub.
2. Under **Assets**, download:
   - `Cinder-<version>-macOS.dmg` — Universal macOS installer
   - `checksums.sha256` *(optional)* — SHA-256 verification file
3. *(Optional)* Verify the download integrity in Terminal:
   ```bash
   shasum -a 256 -c checksums.sha256
   ```
4. Open the `.dmg` file and drag **Cinder.app** into your **Applications** folder.

> **Prefer downloading from Terminal?** You can fetch the latest release directly with GitHub CLI:
> ```bash
> gh release download --repo k-wrk/Cinder --pattern "*.dmg"
> ```

> [!IMPORTANT]
> **First launch (macOS Gatekeeper):** Because Cinder is not yet signed with a paid Apple Developer ID certificate, macOS may show an "unidentified developer" warning on first launch. You can allow it in **System Settings → Privacy & Security → Open Anyway**, or remove the quarantine attribute once from Terminal:
> ```bash
> xattr -cr /Applications/Cinder.app
> ```

### 2. Homebrew

```bash
brew tap k-wrk/tap
brew install --formula k-wrk/tap/cinder
```

> **Note:** Always use the qualified `k-wrk/tap/cinder` name (not `brew install cinder`), as Homebrew's official cask registry has an unrelated disabled `cinder` C++ library.

### 3. Build from Source (Cargo)

Requires **macOS 12+** and **Rust** (`rustup.rs`):

```bash
git clone https://github.com/k-wrk/Cinder.git
cd Cinder
cargo run --release
```

To build a standalone macOS `.app` bundle and `.dmg` installer locally:

```bash
./scripts/bundle-macos.sh
# Outputs:
#   dist/Cinder.app
#   dist/Cinder-<version>-macOS.dmg
```

---

## What Cinder Scans

| Category | What it inspects |
| :--- | :--- |
| **Smart Scan** | Parallel full-system overview across all major caches, dev tools, AI models, and large files |
| **System & App Caches** | Spotify, Slack, Discord, Telegram, Mail downloads, macOS crash logs & orphan sandbox containers |
| **Developer Tools** | Xcode (DerivedData, Simulators, Archives), Cargo, Gradle, Go, uv/pip/poetry, npm, pnpm, Yarn, Homebrew, Composer, Nerd Fonts & ephemeral Claude logs (strictly preserves `MEMORY.md` & preferences) |
| **Project Artifacts** | Heavy expendable build folders across workspaces (`target/`, `node_modules/`, `.venv/`, `.next/`, `dist/`) |
| **Browser Caches** | Chrome, Arc, Brave, Safari, Firefox, Zen, and DuckDuckGo cache stores |
| **AI Models & Caches** | Local model weights and caches in `~/.ollama/models` and `~/.cache/huggingface` |
| **App Support & Orphans** | Heavy `~/Library/Application Support` folders, highlighting orphaned leftovers from uninstalled apps |
| **Docker & VMs** | `Docker.raw` VM disk images and unused containers, images, and volumes (`docker system prune`) |
| **Largest Files** | Top 50 largest files across `~/Documents`, `~/Downloads`, and user dump folders |
| **Unused Applications** | Large apps inactive for >30 days & bulky Homebrew Casks |

---

## Permissions (Full Disk Access)

Cinder works out of the box for user caches and workspaces. To inspect protected macOS locations (such as Mail downloads, Safari caches, or reading `~/.Trash` size directly), grant **Full Disk Access** using the button in the bottom-left corner of the sidebar (**System Settings → Privacy & Security → Full Disk Access**).

---

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| <kbd>⌘</kbd> + <kbd>F</kbd> | Focus search / filter bar |
| <kbd>⌘</kbd> + <kbd>R</kbd> | Rescan current category & refresh disk usage |
| <kbd>Esc</kbd> | Close active modal or dismiss item inspector |

---

## License

Distributed under the **PolyForm Noncommercial License 1.0.0** ([LICENSE](LICENSE)).

- Free for personal, academic, educational, and non-commercial research use.
- Commercial use or use for commercial gain is strictly prohibited without prior written agreement.
