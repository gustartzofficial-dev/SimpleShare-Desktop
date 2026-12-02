//! Linux runs the room on Chromium through Tauri 3's CEF runtime. Chromium brings
//! WebRTC, VP8/H.264 decoding and PipeWire screen capture itself, so nothing here
//! adapts the page's media APIs; it only configures Chromium and its permissions.
use std::path::PathBuf;
use tauri::webview::{PermissionKind, PermissionResponse};
use tauri::Manager;
use tauri_runtime_cef::{AutoplayPolicy, Cef};

/// The profile folder `setup` opens: the QA override, or the XDG config folder
/// for this identifier. Chromium's cache root lives inside it, so each webview's
/// `data_directory` resolves to the exact folder the app asks for.
pub fn profile_directory() -> PathBuf {
    if std::env::args().any(|a| a == "--qa") {
        if let Some(dir) = std::env::var_os("SIMPLESHARE_QA_PROFILE").filter(|d| !d.is_empty()) {
            return PathBuf::from(dir);
        }
    }
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|d| !d.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(std::env::temp_dir);
    config.join(if std::env::args().any(|a| a == "--qa") {
        "dev.simpleshare.desktop.qa"
    } else {
        "dev.simpleshare.desktop"
    })
}

/// Chromium's profile for the shell and the room. Kept apart from the WebKitGTK
/// data of earlier releases, which Chromium cannot read.
pub fn web_data(directory: &std::path::Path) -> PathBuf {
    directory.join("chromium")
}

pub fn runtime() -> Cef {
    let root = web_data(&profile_directory());
    let _ = std::fs::create_dir_all(&root);
    let runtime = Cef::default();
    // SIMPLESHARE_DISABLE_GPU=1 keeps Chromium off the graphics driver: its GPU process
    // runs on SwiftShader, the software renderer CEF ships (libvk_swiftshader.so), instead
    // of being switched off. Used on CI machines, which have no graphics card: there the
    // hardware GPU process cannot start and WebRTC waits forever for it, while turning the
    // GPU process off entirely stalled the page earlier still. Also a way out for a desktop
    // whose graphics driver does not work with Chromium.
    let runtime = if std::env::var_os("SIMPLESHARE_DISABLE_GPU").is_some_and(|v| v == "1") {
        runtime.command_line_args([
            ("use-gl", Some("angle")),
            ("use-angle", Some("swiftshader")),
            ("enable-unsafe-swiftshader", None),
        ])
    } else {
        runtime
    };
    runtime
        .root_cache_path(root)
        // Screen and window capture through xdg-desktop-portal on Wayland and X11.
        .enable_features(["WebRTCPipeWireCapturer"])
        // Remote screens and their audio start without a click, as on Windows.
        .autoplay(AutoplayPolicy::NoUserGestureRequired)
}

/// Permissions for the pinned room. Screen capture goes to Chromium's own picker,
/// which on Linux is the desktop portal; SimpleShare never uses a microphone.
pub fn permission(trusted_page: bool, kind: PermissionKind) -> PermissionResponse {
    match kind {
        PermissionKind::Microphone => PermissionResponse::Deny,
        _ if !trusted_page => PermissionResponse::Deny,
        PermissionKind::Camera => PermissionResponse::Allow,
        // An Allow here would share the whole desktop without a picker.
        PermissionKind::DisplayCapture => PermissionResponse::Default,
        _ => PermissionResponse::Default,
    }
}

pub fn smoke_probe(app: &tauri::AppHandle) {
    if !std::env::args().any(|a| a == "--qa")
        || std::env::var("SIMPLESHARE_LINUX_SMOKE").as_deref() != Ok("1")
    {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let result = (|| -> Result<f64, String> {
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
            loop {
                let ready = {
                    let state = app.state::<crate::AppState>();
                    let inner = state.inner.lock().unwrap();
                    inner.snapshot.is_some()
                        && inner
                            .profile
                            .data
                            .site_preferences
                            .get("simpleshare-name")
                            .is_some_and(|v| v == "Linux native smoke")
                };
                if ready {
                    break;
                }
                if std::time::Instant::now() > deadline {
                    return Err("The Linux room bridge did not become ready".into());
                }
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            crate::compact(&app, true)?;
            std::thread::sleep(std::time::Duration::from_millis(700));
            let window = app.get_window("main").ok_or("Missing QA window")?;
            let width = window.inner_size().map_err(|e| e.to_string())?.width as f64
                / window.scale_factor().map_err(|e| e.to_string())?;
            crate::compact(&app, false)?;
            if width > 500.0 {
                return Err(format!(
                    "Linux compact mode did not shrink the window: {width}px"
                ));
            }
            Ok(width)
        })();
        let state = app.state::<crate::AppState>();
        let directory = state.inner.lock().unwrap().profile.directory.clone();
        let _ = std::fs::write(
            directory.join("desktop-smoke.json"),
            serde_json::to_vec(&match result {
                Ok(width) => serde_json::json!({"compactWidth":width}),
                Err(error) => serde_json::json!({"error":error}),
            })
            .unwrap(),
        );
    });
}
