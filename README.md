<p align="center">
  <img src="assets/icon.png" width="96" height="96" alt="LuaProtect app icon">
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/lockup-on-dark.png">
    <img src="assets/lockup-on-light.png" height="44" alt="LuaProtect">
  </picture>
</p>

<p align="center">
  The native desktop app for the <a href="https://dashboard.luaprotect.dev">LuaProtect dashboard</a>.<br>
  Windows, macOS and Linux. Small, fast, written in Rust.
</p>

<p align="center">
  <a href="../../releases"><b>Download</b></a> |
  <a href="https://dashboard.luaprotect.dev">Dashboard</a> |
  <a href="https://luaprotect.dev">Website</a>
</p>

---

## Download

Grab the installer for your system from the [latest release](../../releases/latest):

| System | File |
| --- | --- |
| Windows | `LuaProtect-Setup-x64.exe` (installs per user, no admin needed) |
| macOS | `LuaProtect-macOS.dmg` (drag LuaProtect to Applications) |
| Linux | `LuaProtect-linux-amd64.deb` |


## What it is

LuaProtect Desktop shows your dashboard in its own window with a clean, frameless topbar. It uses the
webview your OS already ships (WebView2, WKWebView or WebKitGTK) through [wry](https://github.com/tauri-apps/wry)
and [tao](https://github.com/tauri-apps/tao), so it stays tiny and starts instantly.

- Frameless window with a custom topbar (native traffic lights on macOS)
- Remembers window size and position
- Keyboard shortcuts
- Sign-in through your normal browser, so your existing LuaProtect, Discord and Google sessions just work
- The dashboard knows it runs in the app and shows the app version in the account menu

| Shortcut | Action |
| --- | --- |
| `Ctrl/Cmd` + `R` | Reload |
| `Alt` + `←` / `→` | Back / forward |
| `F11` | Toggle fullscreen |

## Updates

Every push to `main` builds Windows, macOS and Linux binaries and publishes a
[release](../../releases) (version `major.minor` from `Cargo.toml` plus the CI run number). The app checks
for a newer release on launch and every five minutes, downloads the binary for your platform, verifies its
SHA-256 against the release's `.sha256` file and shows **Restart to update to vX** in the topbar. Only assets
of this repository's own releases on github.com are ever downloaded.

Checks use the last release ETag to avoid downloading unchanged metadata. On errors, retries
back off to at most an hour. Polling stops once an update is staged.

After restart, the app shows a short change list until dismissed with Continue, Enter or Escape.
For a release, edit `release-notes.txt` with up to three plain-text highlights, one per line.
If unchanged since the previous tag, CI bundles up to three recent commit titles instead.
The notes are built into the app and work offline.

> The updater reads the public GitHub API, so releases must be public for it to find them.

## Only the dashboard

The app opens `dashboard.luaprotect.dev` and nothing else. That is fixed in the binary: no argument or
environment variable can point it elsewhere. Every other link, including other LuaProtect sites, opens
in your normal browser. The one exception is Cloudflare's Turnstile widget, which the login form embeds.

## Signing in

Email and password sign-in happens inside the app. **Continue with your browser**, Discord and Google open
your browser. The first uses the LuaProtect session you already have there:

1. The app opens `dashboard.luaprotect.dev/desktop-login` with a one-time challenge.
2. You sign in (if needed) and confirm. The page hands a single-use code, valid for 60 seconds, to the
   app on `127.0.0.1`.
3. The app redeems the code with its secret verifier (PKCE-style). That signs in the app only.

## Build from source

You need a recent stable [Rust](https://rustup.rs) toolchain.

```sh
cargo build --release
```

The binary is written to `target/release/LuaProtect` (`LuaProtect.exe` on Windows).

On Debian/Ubuntu install the system libraries first:

```sh
sudo apt install build-essential pkg-config libwebkit2gtk-4.1-dev libgtk-3-dev \
  libxdo-dev libayatana-appindicator3-dev librsvg2-dev libssl-dev
```

## Platform notes

- **Windows:** needs the WebView2 runtime (preinstalled on Windows 11).
- **macOS:** release builds are not code-signed or notarized yet. Right-click the app and choose Open the first time.
- **Linux:** needs WebKitGTK 4.1. Frameless dragging and resizing depend on your window manager.

Window geometry is stored in `LuaProtect/window.json` in your OS config directory.

## License

The source is public for **transparency only**: you can read it to see what the app does, but it is not
open source. Copying, modifying and redistributing it is not allowed. See [LICENSE](LICENSE).
