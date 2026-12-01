# SimpleShare Desktop v0.5.0 — Linux runs on Chromium

- **Watching works on Linux.** The room now runs on Chromium (Tauri 3's CEF runtime) instead of WebKitGTK. Video calling, VP8/H.264 decoding and screen capture come from the same engine as Chrome and the Windows app, so streams no longer stay black on Arch, NVIDIA or other distributions.
- **Screen sharing through the desktop portal.** Share screen opens the system picker (xdg-desktop-portal with PipeWire) on Wayland and X11.
- **No more WebRTC add-on.** The experimental Rust WebRTC transport and its Cloudflare workarounds are gone from the Linux build.
- **Same profile.** Saved rooms, names and preferences carry over. The room's browser data starts fresh in a new `chromium` folder, because Chromium cannot read WebKitGTK's.

Linux packages are larger because they carry Chromium. Linux needs xdg-desktop-portal and the backend for your desktop for screen sharing, and pulseaudio-utils for application audio. Windows is unchanged in this release.

# SimpleShare Desktop v0.4.0 — Audio where it belongs, on more desktops

- **Audio sources in one place.** With website 6.3.1, Audio beside Share screen opens add/change/remove source and separate mix controls. Opening the panel does not mute your stream.
- **Extra audio without another picture.** The desktop app uses its application-only audio picker, preserving the active screen and outgoing audio track.
- **A SimpleShare welcome.** Branded Windows setup artwork and a matching Linux AppImage installation screen.
- **Linux x64.** AppImage and .deb packages, system desktop-portal screen selection, PulseAudio / pipewire-pulse application playback capture, favorites and compact mode.
- **Updates that match the installation.** Windows and AppImage use signed updates; .deb installations link to package releases. Existing profile data and updater keys are retained.

Linux needs a working PipeWire desktop portal and the appropriate desktop backend; application audio also needs pulseaudio-utils. Per-stream monitoring depends on the audio server. Windows game-capture restrictions remain platform dependent. See README.md and VALIDATION.md.

Install the Windows setup over your current version. For Linux, use the .deb package manager flow or run the AppImage with --install. Keep the source-upload and changed-files-upload folders for repository changes; they are not release binaries.
