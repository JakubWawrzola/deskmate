//! Sensors that read the signed-in user's session. The definition registry
//! and the sensors that need no user (CPU, memory, disks, network, power,
//! hardware) live in deskmate-core; the collector here adds its values to
//! theirs.

use std::collections::HashMap;

pub use deskmate_core::sensors::{is_enabled, static_defs, OwnedSensorDef};

/// Collector state kept between ticks.
#[cfg_attr(
    not(windows),
    allow(dead_code, reason = "the clipboard sensor is part of the Windows app")
)]
pub struct Collector {
    machine: deskmate_core::sensors::MachineCollector,
    last_clipboard_fingerprint: Option<u64>,
    approved_clipboard_fingerprint: Option<u64>,
    /// Game controller input for the idle sensors, while they are on.
    gamepad: Option<crate::gamepad::Watcher>,
    /// The display state registration, while the screen sensor is on.
    screen: Option<crate::monitor::screen_state::Watcher>,
}

impl Collector {
    pub fn new() -> Self {
        Self {
            machine: deskmate_core::sensors::MachineCollector::new(),
            last_clipboard_fingerprint: None,
            approved_clipboard_fingerprint: None,
            gamepad: None,
            screen: None,
        }
    }

    /// Collects values for ENABLED sensors. Key = sensor id, value = MQTT payload.
    pub fn collect(
        &mut self,
        cfg: &crate::config::AppConfig,
        mqtt_connected: bool,
    ) -> (HashMap<String, String>, Vec<OwnedSensorDef>) {
        let (mut out, hardware_defs) = self.machine.collect(cfg);

        if is_enabled(cfg, "current_user") {
            out.insert(
                "current_user".into(),
                std::env::var("USERNAME").unwrap_or_else(|_| "?".into()),
            );
        }

        #[cfg(windows)]
        {
            let idle_on = is_enabled(cfg, "idle");
            let last_active_on = is_enabled(cfg, "last_active");
            if idle_on || last_active_on {
                if self.gamepad.is_none() {
                    self.gamepad = crate::gamepad::Watcher::start();
                }
                let idle = crate::gamepad::combined_idle_seconds(
                    win::idle_seconds(),
                    self.gamepad
                        .as_ref()
                        .and_then(crate::gamepad::Watcher::idle_seconds),
                );
                if idle_on {
                    out.insert("idle".into(), idle.to_string());
                }
                if last_active_on {
                    out.insert("last_active".into(), last_active(idle));
                }
            } else {
                // Stops polling the controllers.
                self.gamepad = None;
            }
            crate::custom_sensors::collect(cfg, &mut out);
            if is_enabled(cfg, "session_locked") {
                out.insert(
                    "session_locked".into(),
                    if win::is_locked() { "ON" } else { "OFF" }.into(),
                );
            }
            if is_enabled(cfg, "presenting") {
                out.insert(
                    "presenting".into(),
                    if win::is_presenting() { "ON" } else { "OFF" }.into(),
                );
            }
            if is_enabled(cfg, "screen_on") {
                if self.screen.is_none() {
                    self.screen = crate::monitor::screen_state::Watcher::start();
                }
                if let Some(on) = self
                    .screen
                    .as_ref()
                    .and_then(crate::monitor::screen_state::Watcher::screen_on)
                {
                    out.insert("screen_on".into(), if on { "ON" } else { "OFF" }.into());
                }
            } else {
                self.screen = None;
            }
            if is_enabled(cfg, "user_state") {
                if let Some(state) = crate::user_state::current(&cfg.game_programs) {
                    out.insert("user_state".into(), state.into());
                }
            }
            // State of the mute switch. Published unconditionally so the switch
            // follows mute changes made on the computer itself, not only ones
            // Home Assistant asked for.
            if let Some(muted) = crate::sys_commands::audio_muted() {
                out.insert("audio_mute".into(), if muted { "ON" } else { "OFF" }.into());
            }
            crate::audio::collect(cfg, &mut out);
            crate::monitor::brightness::collect(cfg, &mut out);
            crate::display_layout::collect(cfg, &mut out);
            if is_enabled(cfg, "active_window") {
                out.insert("active_window".into(), truncate(&win::active_window(), 250));
            }
            if is_enabled(cfg, "wifi_ssid") {
                out.insert(
                    "wifi_ssid".into(),
                    win::wifi_ssid().unwrap_or_else(|| "not connected".into()),
                );
            }
            if mqtt_connected {
                self.collect_clipboard(cfg, &mut out);
            }
            if is_enabled(cfg, "camera_in_use") {
                out.insert(
                    "camera_in_use".into(),
                    if crate::media_activity::camera_in_use() {
                        "ON"
                    } else {
                        "OFF"
                    }
                    .into(),
                );
            }
            if is_enabled(cfg, "mic_in_use") {
                out.insert(
                    "mic_in_use".into(),
                    if crate::media_activity::microphone_in_use() {
                        "ON"
                    } else {
                        "OFF"
                    }
                    .into(),
                );
            }
            if is_enabled(cfg, "volume") {
                if let Some(v) = crate::sys_commands::get_volume() {
                    out.insert("volume".into(), v.to_string());
                }
            }
            crate::app_volume::collect(&cfg.app_volume_programs, &mut out);
            // media: a single SMTC query for all 4 sensors
            let media_on = ["media_title", "media_artist", "media_app", "media_status"]
                .iter()
                .any(|id| is_enabled(cfg, id));
            if media_on {
                let info = crate::media::current();
                let (t, a, app, st) = match info {
                    Some(m) => (m.title, m.artist, m.app, m.status),
                    None => ("none".into(), "none".into(), "none".into(), "idle".into()),
                };
                if is_enabled(cfg, "media_title") {
                    out.insert("media_title".into(), truncate(&t, 250));
                }
                if is_enabled(cfg, "media_artist") {
                    out.insert("media_artist".into(), truncate(&a, 250));
                }
                if is_enabled(cfg, "media_app") {
                    out.insert("media_app".into(), app);
                }
                if is_enabled(cfg, "media_status") {
                    out.insert("media_status".into(), st);
                }
            }
        }
        // The session sensors of the Linux preview (linux/sensors.rs). The
        // clipboard stays off there, so the connection state is not needed.
        #[cfg(not(windows))]
        {
            let _ = mqtt_connected;
            crate::linux::sensors::collect(cfg, &mut out);
        }

        (out, hardware_defs)
    }

    #[cfg(windows)]
    fn collect_clipboard(
        &mut self,
        cfg: &crate::config::AppConfig,
        out: &mut HashMap<String, String>,
    ) {
        use std::hash::{DefaultHasher, Hash, Hasher};

        let mode = cfg.clipboard_read_mode.as_str();
        if mode == "off" || win::is_locked() {
            self.last_clipboard_fingerprint = None;
            self.approved_clipboard_fingerprint = None;
            return;
        }
        let Some(content) = crate::clipboard::get_text() else {
            return;
        };
        let mut hasher = DefaultHasher::new();
        content.hash(&mut hasher);
        let fingerprint = hasher.finish();

        if mode == "automatic" {
            if self.last_clipboard_fingerprint != Some(fingerprint) {
                crate::security::audit("clipboard_read", "automatic");
            }
            self.last_clipboard_fingerprint = Some(fingerprint);
            out.insert("clipboard".into(), truncate(&content, 240));
            return;
        }

        if mode != "confirm" {
            return;
        }
        if self.last_clipboard_fingerprint != Some(fingerprint) {
            self.last_clipboard_fingerprint = Some(fingerprint);
            let approved = crate::security::confirm(
                "Deskmate clipboard access",
                &format!(
                    "Home Assistant wants to receive the current clipboard ({} characters).\n\nAllow this value to be published until the clipboard changes?",
                    content.chars().count()
                ),
            );
            self.approved_clipboard_fingerprint = approved.then_some(fingerprint);
            crate::security::audit(
                "clipboard_read_confirmation",
                if approved { "approved" } else { "denied" },
            );
        }
        if self.approved_clipboard_fingerprint == Some(fingerprint) {
            out.insert("clipboard".into(), truncate(&content, 240));
        }
    }
}

#[cfg(windows)]
pub fn session_locked() -> bool {
    win::is_locked()
}

/// logind's lock hint on Linux; unknown counts as unlocked, as before.
#[cfg(not(windows))]
pub fn session_locked() -> bool {
    crate::linux::session::locked().unwrap_or(false)
}

/// Time of the last keyboard or mouse input as UTC ISO 8601, to the minute so
/// an active user does not produce a new state every publish interval.
pub(crate) fn last_active(idle_seconds: u64) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let at = now.saturating_sub(idle_seconds) / 60 * 60;
    iso8601_utc(at)
}

/// Unix seconds -> "YYYY-MM-DDTHH:MM:SS+00:00" (civil-from-days, no date crate).
fn iso8601_utc(unix: u64) -> String {
    let days = (unix / 86_400) as i64;
    let secs = unix % 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}+00:00",
        secs / 3600,
        secs % 3600 / 60,
        secs % 60
    )
}

#[cfg(windows)]
fn truncate(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.into()
    } else {
        s.chars().take(n).collect()
    }
}

#[cfg(windows)]
pub mod win {
    use windows::Win32::Foundation::{CloseHandle, HWND};
    use windows::Win32::System::RemoteDesktop::{
        WTSFreeMemory, WTSQuerySessionInformationW, WTSSessionInfoEx, WTSINFOEXW,
        WTS_CURRENT_SESSION, WTS_SESSIONSTATE_LOCK, WTS_SESSIONSTATE_UNLOCK,
    };
    use windows::Win32::System::StationsAndDesktops::{
        CloseDesktop, OpenInputDesktop, DESKTOP_ACCESS_FLAGS, DESKTOP_CONTROL_FLAGS,
    };
    use windows::Win32::System::SystemInformation::GetTickCount;
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_FORMAT,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
    use windows::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetWindowTextW, GetWindowThreadProcessId,
    };

    pub fn idle_seconds() -> u64 {
        unsafe {
            let mut lii = LASTINPUTINFO {
                cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
                dwTime: 0,
            };
            if GetLastInputInfo(&mut lii).as_bool() {
                let now = GetTickCount();
                (now.wrapping_sub(lii.dwTime) / 1000) as u64
            } else {
                0
            }
        }
    }

    /// Session locked = Windows reports the session as locked, or, when it
    /// gives no clear answer, the input desktop cannot be opened with
    /// SWITCHDESKTOP rights. The lock screen that only shows the clock keeps
    /// the user's desktop as the input desktop, so the desktop check alone
    /// misses it. The desktop check must not overrule an explicit "unlocked":
    /// the User Account Control prompt runs on the secure desktop too, and
    /// the session is not locked while it is up.
    pub fn is_locked() -> bool {
        locked_from(session_lock_flag(), input_desktop_refused())
    }

    /// `session_flag` is `SessionFlags` of the session, `None` when Windows
    /// did not answer.
    pub(super) fn locked_from(session_flag: Option<u32>, input_desktop_refused: bool) -> bool {
        match session_flag {
            Some(WTS_SESSIONSTATE_LOCK) => true,
            Some(WTS_SESSIONSTATE_UNLOCK) => false,
            _ => input_desktop_refused,
        }
    }

    fn input_desktop_refused() -> bool {
        // SAFETY: OpenInputDesktop takes no pointers; the handle it returns is
        // closed before leaving the block.
        unsafe {
            const DESKTOP_SWITCHDESKTOP: DESKTOP_ACCESS_FLAGS = DESKTOP_ACCESS_FLAGS(0x0100);
            match OpenInputDesktop(DESKTOP_CONTROL_FLAGS(0), false, DESKTOP_SWITCHDESKTOP) {
                Ok(h) => {
                    let _ = CloseDesktop(h);
                    false
                }
                Err(_) => true,
            }
        }
    }

    /// The lock state Windows keeps for this session.
    fn session_lock_flag() -> Option<u32> {
        // SAFETY: `buffer` and `bytes` are valid out-pointers. On success WTS
        // returns a buffer of `bytes` bytes holding one WTSINFOEXW; it is read
        // only when it is at least that large, the union only at the level
        // that says which member it holds, and the buffer is released with
        // WTSFreeMemory, as the API requires.
        unsafe {
            let mut buffer = windows::core::PWSTR::null();
            let mut bytes = 0u32;
            if WTSQuerySessionInformationW(
                None,
                WTS_CURRENT_SESSION,
                WTSSessionInfoEx,
                &mut buffer,
                &mut bytes,
            )
            .is_err()
                || buffer.is_null()
            {
                return None;
            }
            let flag = if bytes as usize >= std::mem::size_of::<WTSINFOEXW>() {
                let info = std::ptr::read_unaligned(buffer.0 as *const WTSINFOEXW);
                if info.Level == 1 {
                    Some(info.Data.WTSInfoExLevel1.SessionFlags as u32)
                } else {
                    None
                }
            } else {
                None
            };
            WTSFreeMemory(buffer.0 as *mut _);
            flag
        }
    }

    /// Windows' own notification-state check: true while a full-screen app, a
    /// game, a presentation or Do Not Disturb would suppress notifications.
    /// This is the same signal the shell uses, so it stays correct for apps
    /// that go full screen in ways a window-rectangle comparison would miss.
    pub fn is_presenting() -> bool {
        use windows::Win32::UI::Shell::{
            SHQueryUserNotificationState, QUNS_BUSY, QUNS_PRESENTATION_MODE,
            QUNS_RUNNING_D3D_FULL_SCREEN,
        };
        unsafe {
            match SHQueryUserNotificationState() {
                Ok(state) => matches!(
                    state,
                    QUNS_PRESENTATION_MODE | QUNS_RUNNING_D3D_FULL_SCREEN | QUNS_BUSY
                ),
                Err(_) => false,
            }
        }
    }

    /// The full path of the program whose window is in front, or None when
    /// there is no such window or Windows does not tell.
    pub fn foreground_program_path() -> Option<String> {
        // SAFETY: the buffer and its length are valid for the call that
        // fills them, the process handle is closed before leaving the block,
        // and `length` is what the call wrote, so the slice is in bounds.
        unsafe {
            let window: HWND = GetForegroundWindow();
            if window.0.is_null() {
                return None;
            }
            let mut pid = 0u32;
            GetWindowThreadProcessId(window, Some(&mut pid));
            if pid == 0 {
                return None;
            }
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
            let mut buffer = [0u16; 1024];
            let mut length = buffer.len() as u32;
            let read = QueryFullProcessImageNameW(
                process,
                PROCESS_NAME_FORMAT(0),
                windows::core::PWSTR(buffer.as_mut_ptr()),
                &mut length,
            );
            let _ = CloseHandle(process);
            read.ok()?;
            Some(String::from_utf16_lossy(&buffer[..length as usize]))
        }
    }

    /// "Window title (process.exe)"
    pub fn active_window() -> String {
        unsafe {
            let hwnd: HWND = GetForegroundWindow();
            if hwnd.0.is_null() {
                return "none".into();
            }
            let mut buf = [0u16; 512];
            let len = GetWindowTextW(hwnd, &mut buf);
            let title = String::from_utf16_lossy(&buf[..len.max(0) as usize]);
            let mut pid = 0u32;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            let proc_name = if pid != 0 {
                match OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
                    Ok(h) => {
                        let mut pbuf = [0u16; 512];
                        let mut plen = pbuf.len() as u32;
                        let name = if QueryFullProcessImageNameW(
                            h,
                            PROCESS_NAME_FORMAT(0),
                            windows::core::PWSTR(pbuf.as_mut_ptr()),
                            &mut plen,
                        )
                        .is_ok()
                        {
                            let full = String::from_utf16_lossy(&pbuf[..plen as usize]);
                            full.rsplit('\\').next().unwrap_or("").to_string()
                        } else {
                            String::new()
                        };
                        let _ = CloseHandle(h);
                        name
                    }
                    Err(_) => String::new(),
                }
            } else {
                String::new()
            };
            if title.is_empty() && proc_name.is_empty() {
                "none".into()
            } else if proc_name.is_empty() {
                title
            } else {
                format!("{} ({})", title, proc_name)
            }
        }
    }

    /// Fallback for media_activity: CapabilityAccessManager ConsentStore, where
    /// LastUsedTimeStop == 0 meant "currently in use". Current Windows 11 builds
    /// no longer reset it while an app is capturing (GitHub issue #4), so this
    /// is used only when the live Core Audio / Media Foundation source is
    /// unavailable. capability: "webcam" | "microphone".
    pub fn capability_in_use(capability: &str) -> bool {
        use winreg::enums::HKEY_CURRENT_USER;
        use winreg::RegKey;
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let base = format!(
            "Software\\Microsoft\\Windows\\CurrentVersion\\CapabilityAccessManager\\ConsentStore\\{capability}"
        );
        let Ok(root) = hkcu.open_subkey(&base) else {
            return false;
        };
        // packaged apps = direct subkeys; desktop apps = NonPackaged\*
        let check = |key: &RegKey| -> bool {
            key.enum_keys().flatten().any(|name| {
                key.open_subkey(&name)
                    .ok()
                    .and_then(|sub| sub.get_value::<u64, _>("LastUsedTimeStop").ok())
                    .map(|stop| stop == 0)
                    .unwrap_or(false)
            })
        };
        if check(&root) {
            return true;
        }
        root.open_subkey("NonPackaged")
            .map(|np| check(&np))
            .unwrap_or(false)
    }

    /// SSID via netsh (no stable API in the windows crate without wlansvc COM)
    pub fn wifi_ssid() -> Option<String> {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW - without this, netsh flashes a black cmd window every interval
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let out = std::process::Command::new("netsh")
            .args(["wlan", "show", "interfaces"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .ok()?;
        let text = String::from_utf8_lossy(&out.stdout).to_string();
        for line in text.lines() {
            let l = line.trim();
            // first line "SSID" (not BSSID)
            if l.starts_with("SSID") && !l.starts_with("BSSID") {
                return l
                    .split(':')
                    .nth(1)
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty());
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::iso8601_utc;

    #[test]
    fn formats_unix_time_as_iso8601_utc() {
        assert_eq!(iso8601_utc(0), "1970-01-01T00:00:00+00:00");
        assert_eq!(iso8601_utc(951_782_400), "2000-02-29T00:00:00+00:00");
        assert_eq!(iso8601_utc(1_791_900_000), "2026-10-13T14:00:00+00:00");
        assert_eq!(iso8601_utc(4_102_444_799), "2099-12-31T23:59:59+00:00");
    }

    #[cfg(windows)]
    #[test]
    fn explicit_unlock_beats_the_desktop_check() {
        use super::win::locked_from;
        use windows::Win32::System::RemoteDesktop::{
            WTS_SESSIONSTATE_LOCK, WTS_SESSIONSTATE_UNKNOWN, WTS_SESSIONSTATE_UNLOCK,
        };

        // The clock screen: Windows says locked, the input desktop is still ours.
        assert!(locked_from(Some(WTS_SESSIONSTATE_LOCK), false));
        // The UAC prompt: the secure desktop is up, but the session is not locked.
        assert!(!locked_from(Some(WTS_SESSIONSTATE_UNLOCK), true));
        assert!(!locked_from(Some(WTS_SESSIONSTATE_UNLOCK), false));
        // Windows says locked, whatever the desktop check finds.
        assert!(locked_from(Some(WTS_SESSIONSTATE_LOCK), true));
        // No clear answer from Windows: the desktop check decides.
        assert!(locked_from(Some(WTS_SESSIONSTATE_UNKNOWN), true));
        assert!(locked_from(None, true));
        assert!(!locked_from(Some(WTS_SESSIONSTATE_UNKNOWN), false));
        assert!(!locked_from(None, false));
    }
}
