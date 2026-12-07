//! Deskmate - Windows companion for Home Assistant, with a Linux preview.
//! Composition root: state, tauri commands, tray, window.

mod actions;
mod app_volume;
mod audio;
mod autostart;
mod clipboard;
mod custom_sensors;
mod dashboard;
mod discovery;
mod display_layout;
#[cfg(windows)]
mod family;
mod farewell;
mod gamepad;
mod ha_api;
mod hardware_monitor;
mod hotkeys;
mod http_client;
mod i18n;
mod keys;
mod link;
mod link_files;
#[cfg(target_os = "linux")]
mod linux;
mod media;
#[cfg(windows)]
mod media_activity;
mod media_art;
mod media_player;
mod monitor;
mod mqtt;
mod notify;
mod notify_tags;
mod platform;
#[cfg(windows)]
mod power_events;
mod processes;
mod sensors;
mod service;
mod state;
#[cfg(windows)]
mod streamdeck;
mod sys_commands;
mod transport;
mod tts;
#[cfg(windows)]
mod uninstall;
mod updates;
#[cfg(windows)]
mod user_state;

// These modules live in deskmate-core. The re-export keeps them reachable as
// `crate::config`, `crate::consts` and so on for the rest of the app. The
// app's own `sensors`, `sys_commands` and `discovery` hold what needs the
// user's session and re-export the rest from deskmate-core.
#[cfg(windows)]
pub(crate) use deskmate_core::cpu_temperature;
pub(crate) use deskmate_core::{config, consts, seat, security};

use std::collections::HashMap;
use std::sync::atomic::Ordering;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager, State};

use config::AppConfig;
use state::AppState;

#[derive(serde::Serialize)]
struct ConfigView {
    config: AppConfig,
    has_password: bool,
    has_link_key: bool,
    has_cascade_key: bool,
}

#[derive(serde::Serialize)]
struct Snapshot {
    status: state::StatusView,
    sensor_values: HashMap<String, String>,
    published_count: u64,
    notifications: Vec<notify::NotifyRecord>,
    sensor_defs: Vec<sensors::OwnedSensorDef>,
    command_defs: Vec<sys_commands::CommandDef>,
    hostname: String,
    /// whether the HA API channel (URL + token) is configured
    ha_configured: bool,
    /// a newer release found by the update check
    update: Option<updates::UpdateInfo>,
}

#[tauri::command]
async fn get_config(state: State<'_, AppState>) -> Result<ConfigView, String> {
    let cfg = state.config.lock().await.clone();
    let has_password = config::get_password(&cfg).is_some();
    let has_link_key = config::get_link_key(&cfg.node_id).is_some();
    let has_cascade_key = config::get_link_cascade_key(&cfg.node_id).is_some();
    Ok(ConfigView {
        config: cfg,
        has_password,
        has_link_key,
        has_cascade_key,
    })
}

#[tauri::command]
async fn save_config(
    app: AppHandle,
    state: State<'_, AppState>,
    mut new_config: AppConfig,
    password: Option<String>,
    link_key: Option<String>,
    cascade_key: Option<String>,
) -> Result<(), String> {
    new_config.node_id = config::sanitize_id(if new_config.node_id.is_empty() {
        &new_config.device_name
    } else {
        &new_config.node_id
    });
    if !matches!(new_config.theme.as_str(), "system" | "light" | "dark") {
        new_config.theme = "system".into();
    }
    if !config::LANGUAGES.contains(&new_config.language.as_str()) {
        new_config.language = config::SYSTEM_LANGUAGE.into();
    }
    i18n::set_language(&new_config.language);
    if !matches!(new_config.transport.as_str(), "mqtt" | "link") {
        return Err("transport must be mqtt or link".into());
    }
    new_config.link_url = link::normalize_url(&new_config.link_url)?;
    new_config.link_url_remote = link::normalize_url(&new_config.link_url_remote)?;
    new_config.link_file_roots = link_files::normalize_roots(&new_config.link_file_roots)?;
    if !matches!(
        new_config.link_inbox_mode.as_str(),
        "off" | "confirm" | "automatic"
    ) {
        return Err("receiving files must be off, confirm or automatic".into());
    }
    new_config.link_inbox_dir = link_files::normalize_inbox_dir(&new_config.link_inbox_dir)?;
    new_config.link_files_max_mb = new_config.link_files_max_mb.clamp(1, 4096);
    new_config.configured = if new_config.transport == "link" {
        !new_config.link_url.is_empty()
    } else {
        !new_config.broker_host.is_empty()
    };
    if !matches!(new_config.mqtt_transport.as_str(), "tls" | "insecure") {
        return Err("MQTT transport must be tls or insecure".into());
    }
    if new_config.mqtt_transport == "insecure" && !new_config.broker_host_remote.trim().is_empty() {
        return Err(
            "MQTT fallback address requires TLS; plaintext MQTT is trusted-LAN only".into(),
        );
    }
    if !matches!(
        new_config.clipboard_read_mode.as_str(),
        "off" | "confirm" | "automatic"
    ) || !matches!(
        new_config.clipboard_write_mode.as_str(),
        "off" | "confirm" | "automatic"
    ) {
        return Err("clipboard mode must be off, confirm or automatic".into());
    }
    if new_config.broker_port == 0 {
        return Err("MQTT broker port must be between 1 and 65535".into());
    }
    new_config.publish_interval_secs = new_config.publish_interval_secs.clamp(2, 3600);
    let mut custom_ids = std::collections::HashSet::new();
    for command in &mut new_config.custom_commands {
        let normalized_id = config::sanitize_id(&command.id);
        if normalized_id != command.id
            || command.id.is_empty()
            || !custom_ids.insert(command.id.clone())
        {
            return Err(format!(
                "invalid or duplicate custom command id: {}",
                command.id
            ));
        }
        command.name = command.name.trim().chars().take(120).collect();
        if command.name.is_empty()
            || command.command.trim().is_empty()
            || command.command.len() > 8192
        {
            return Err(format!("invalid custom command: {}", command.id));
        }
        if !matches!(command.kind.as_str(), "button" | "switch" | "number")
            || !command.num_min.is_finite()
            || !command.num_max.is_finite()
            || !command.num_step.is_finite()
            || command.num_step <= 0.0
            || command.num_min > command.num_max
        {
            return Err(format!("invalid custom command settings: {}", command.id));
        }
    }
    let mut origins = Vec::new();
    for origin in &new_config.allowed_url_origins {
        let normalized = sys_commands::normalize_allowed_origin(origin)
            .map_err(|e| format!("invalid allowed URL origin '{origin}': {e}"))?;
        if !origins.contains(&normalized) {
            origins.push(normalized);
        }
    }
    new_config.allowed_url_origins = origins;
    // Everything is validated before the first Credential Manager write. The
    // old order deleted the stored pairing key first and could then fail on
    // the cascade check, leaving a computer that had lost its pairing.
    let old = state.config.lock().await.clone();
    // Owned by the backend: changed only through set_start_with_windows / the
    // update check, never by a stale copy the settings page sends back.
    new_config.start_with_windows = old.start_with_windows;
    new_config.update_notified = old.update_notified.clone();
    new_config.update_mode = old.update_mode.clone();
    new_config.update_state = old.update_state.clone();
    new_config.family = old.family.clone();
    new_config.connection_paused = old.connection_paused;
    new_config.streamdeck_enabled = old.streamdeck_enabled;
    // The Home Assistant token is stored per node id, so a renamed node
    // counts as changed settings for the Stream Deck channel as well.
    #[cfg(windows)]
    let ha_settings_changed = old.node_id != new_config.node_id
        || old.ha_url != new_config.ha_url
        || old.ha_url_remote != new_config.ha_url_remote;
    let link_key = link_key
        .map(|key| zeroize::Zeroizing::new(key.trim().to_string()))
        .filter(|key| !key.is_empty());
    let cascade_key = cascade_key.map(|key| zeroize::Zeroizing::new(key.trim().to_string()));
    let new_psk = link_key
        .as_ref()
        .map(|key| link::validate_pairing_key(key))
        .transpose()?;
    let stored_psk = config::get_link_key(&old.node_id)
        .and_then(|key| link::validate_pairing_key(&zeroize::Zeroizing::new(key)).ok());
    let effective_psk = new_psk.as_ref().or(stored_psk.as_ref());
    if new_config.transport == "link" && effective_psk.is_none() {
        return Err("Deskmate Link pairing key is required".into());
    }
    let new_cascade = match cascade_key.as_ref() {
        Some(key) if !key.is_empty() => Some(link::validate_pairing_key(key)?),
        _ => None,
    };
    let cascade_cleared = cascade_key.as_ref().is_some_and(|key| key.is_empty());
    let has_cascade = new_cascade.is_some()
        || (!cascade_cleared && config::get_link_cascade_key(&old.node_id).is_some());
    if new_config.link_cascade && !has_cascade {
        return Err("Cascade encryption needs its own key from Home Assistant".into());
    }
    if let (Some(cascade), Some(psk)) = (new_cascade.as_ref(), effective_psk) {
        if **cascade == **psk {
            return Err(
                "The cascade key must be the separate key Home Assistant shows under Enable cascade encryption, not the pairing key"
                    .into(),
            );
        }
    }

    // clean up an orphaned Credential Manager entry when user/host changes
    if old.username != new_config.username || old.broker_host != new_config.broker_host {
        config::delete_password_for(&old.username, &old.broker_host);
    }
    if let Some(pw) = password {
        config::set_password(&new_config, &pw)?;
    }
    if let Some(key) = link_key.as_ref() {
        config::set_link_key(&new_config.node_id, key)?;
    }
    if let Some(key) = cascade_key.as_ref() {
        config::set_link_cascade_key(&new_config.node_id, key)?;
        if cascade_cleared {
            // otherwise the migration below would bring the old one back
            config::set_link_cascade_key(&old.node_id, "")?;
        }
    }
    // Pairing key, cascade key and HA token follow a renamed node.
    config::migrate_node_secrets(&old.node_id, &new_config.node_id)?;
    let branding = new_config.toast_branding;
    config::save(&new_config)?;
    let tray_config = new_config.clone();
    *state.config.lock().await = new_config;
    // The tray menu is in the language that was just saved.
    let _ = rebuild_tray_menu(&app, &tray_config);
    #[cfg(windows)]
    if ha_settings_changed {
        streamdeck::ha_settings_changed(&app);
    }
    // branding in the background (Start Menu shortcut) + restart the connection with the new config
    std::thread::spawn(move || notify::apply_branding(branding));
    tauri::async_runtime::spawn(transport::restart(app));
    Ok(())
}

#[tauri::command]
async fn get_snapshot(state: State<'_, AppState>) -> Result<Snapshot, String> {
    let cfg = state.config.lock().await.clone();
    let hardware_defs = state.hardware_sensor_defs.lock().await.clone();
    let mut sensor_defs = sensors::static_defs();
    sensor_defs.extend(hardware_defs.iter().cloned());
    let command_defs = sys_commands::COMMAND_DEFS.to_vec();
    // The window lists only what works on Linux, as Home Assistant gets it.
    #[cfg(target_os = "linux")]
    let (sensor_defs, command_defs) =
        linux::entities::for_window(sensor_defs, command_defs, &hardware_defs);
    Ok(Snapshot {
        status: state.status.lock().await.clone(),
        sensor_values: state.sensor_values.lock().await.clone(),
        published_count: state.published_count.load(Ordering::Relaxed),
        notifications: state.notif_history.lock().await.iter().cloned().collect(),
        sensor_defs,
        command_defs,
        hostname: config::hostname(),
        ha_configured: ha_api::is_configured(&cfg),
        update: updates::available(),
    })
}

// ---------- Home Assistant API (F1) ----------

/// Saves the HA URLs + token (token -> Credential Manager, not config.json).
/// Empty token = keep the existing one; token "-" = delete it.
#[tauri::command]
#[cfg_attr(
    not(windows),
    allow(
        unused_variables,
        reason = "the Stream Deck channel exists on Windows only"
    )
)]
async fn set_ha_api(
    app: AppHandle,
    state: State<'_, AppState>,
    url: String,
    url_remote: String,
    token: Option<String>,
) -> Result<(), String> {
    let url = ha_api::normalize_base_url(&url)?;
    let url_remote = ha_api::require_https_base_url(&url_remote)?;
    let cfg = {
        let mut cfg = state.config.lock().await;
        cfg.ha_url = url;
        cfg.ha_url_remote = url_remote;
        cfg.clone()
    };
    config::save(&cfg)?;
    if let Some(t) = token {
        let t = t.trim().to_string();
        if t == "-" {
            ha_api::set_token(&cfg, "")?;
        } else if !t.is_empty() {
            ha_api::set_token(&cfg, &t)?;
        }
    }
    // Clients of the Stream Deck channel read "is Home Assistant set up"
    // once per connection; closing the connections makes them read it again.
    #[cfg(windows)]
    streamdeck::ha_settings_changed(&app);
    Ok(())
}

/// Tests the connection to HA (uses the current config + token).
#[tauri::command]
async fn ha_ping(state: State<'_, AppState>) -> Result<String, String> {
    let cfg = state.config.lock().await.clone();
    tokio::task::spawn_blocking(move || ha_api::ping(&cfg))
        .await
        .unwrap_or_else(|e| Err(e.to_string()))
}

// ---------- Hotkeys (F2) ----------

/// Replaces the hotkey list: save + re-register + device trigger discovery.
/// Returns a list of registration errors (shortcut already taken, etc.) - the rest still works.
#[tauri::command]
async fn update_hotkeys(
    app: AppHandle,
    state: State<'_, AppState>,
    hotkeys: Vec<config::Hotkey>,
) -> Result<Vec<String>, String> {
    // sanitize ids + validate accelerators before saving
    let mut clean = Vec::new();
    for mut h in hotkeys {
        h.id = config::sanitize_id(&h.id);
        if h.id.is_empty() {
            return Err("hotkey id is required".into());
        }
        if !h.accelerator.trim().is_empty() {
            hotkeys::parse(&h.accelerator)?;
        }
        clean.push(h);
    }
    let (cfg, removed) = {
        let mut cfg = state.config.lock().await;
        let old_ids: Vec<String> = cfg.hotkeys.iter().map(|h| h.id.clone()).collect();
        cfg.hotkeys = clean;
        let new_ids: Vec<String> = cfg.hotkeys.iter().map(|h| h.id.clone()).collect();
        let removed: Vec<String> = old_ids
            .into_iter()
            .filter(|i| !new_ids.contains(i))
            .collect();
        (cfg.clone(), removed)
    };
    config::save(&cfg)?;
    let errors = hotkeys::register_all(&app).await;
    // discovery: new/changed triggers + clean up removed ones
    if cfg.transport == "link" {
        transport::refresh_entities(&app).await;
    }
    let client = state.client.lock().await.clone();
    if let Some(client) = client {
        let hardware_defs = state.hardware_sensor_defs.lock().await.clone();
        for (topic, payload) in discovery::build_all(&cfg, &hardware_defs) {
            let _ = client
                .publish(topic, rumqttc::QoS::AtLeastOnce, true, payload)
                .await;
        }
        for id in removed {
            let (topic, payload) = discovery::remove_hotkey(&cfg.node_id, &id);
            let _ = client
                .publish(topic, rumqttc::QoS::AtLeastOnce, true, payload)
                .await;
        }
    }
    Ok(errors)
}

// ---------- Widgets (F3) ----------

#[tauri::command]
async fn update_widgets(
    state: State<'_, AppState>,
    widgets: Vec<config::WidgetItem>,
) -> Result<(), String> {
    let cfg = {
        let mut cfg = state.config.lock().await;
        cfg.widgets = widgets
            .into_iter()
            .filter(|w| !w.entity_id.trim().is_empty())
            .collect();
        cfg.clone()
    };
    config::save(&cfg)
}

#[derive(serde::Serialize)]
struct WidgetState {
    entity_id: String,
    label: String,
    state: String,
    /// whether the entity can be toggled by a click (toggleable domain)
    togglable: bool,
}

/// Widget panel tile states (polled from the widget window every ~3 s).
#[tauri::command]
async fn widget_states(state: State<'_, AppState>) -> Result<Vec<WidgetState>, String> {
    let cfg = state.config.lock().await.clone();
    if !ha_api::is_configured(&cfg) {
        return Err("HA API not configured".into());
    }
    let items = cfg.widgets.clone();
    let ids: Vec<String> = items
        .iter()
        .map(|w| w.entity_id.trim().to_string())
        .collect();
    let cfg2 = cfg.clone();
    let states = tokio::task::spawn_blocking(move || ha_api::get_states_for(&cfg2, &ids))
        .await
        .map_err(|e| e.to_string())?;
    const TOGGLABLE: &[&str] = &[
        "light",
        "switch",
        "fan",
        "input_boolean",
        "media_player",
        "cover",
        "script",
        "scene",
        "automation",
        "humidifier",
        "siren",
    ];
    let out = items
        .iter()
        .map(|w| {
            let id = w.entity_id.trim();
            let found = states.iter().find(|s| s.entity_id == id);
            let friendly = found
                .and_then(|s| s.attributes.get("friendly_name"))
                .and_then(|v| v.as_str())
                .unwrap_or(id)
                .to_string();
            let domain = id.split('.').next().unwrap_or("");
            WidgetState {
                entity_id: id.to_string(),
                label: if w.label.trim().is_empty() {
                    friendly
                } else {
                    w.label.clone()
                },
                state: found
                    .map(|s| s.state.clone())
                    .unwrap_or_else(|| "unavailable".into()),
                togglable: TOGGLABLE.contains(&domain),
            }
        })
        .collect();
    Ok(out)
}

/// Tile click: toggle the entity (scene/script -> turn_on).
#[tauri::command]
async fn widget_toggle(state: State<'_, AppState>, entity_id: String) -> Result<(), String> {
    let cfg = state.config.lock().await.clone();
    tokio::task::spawn_blocking(move || {
        let domain = entity_id.split('.').next().unwrap_or("");
        match domain {
            "scene" | "script" => ha_api::call_service(
                &cfg,
                domain,
                "turn_on",
                Some(&entity_id),
                &serde_json::json!({}),
            ),
            _ => ha_api::toggle(&cfg, &entity_id),
        }
    })
    .await
    .unwrap_or_else(|e| Err(e.to_string()))
}

#[tauri::command]
fn toggle_widget_window(app: AppHandle) {
    actions::toggle_widget_window(&app);
}

// ---------- Tray quick actions (F4) ----------

#[tauri::command]
async fn update_tray_actions(
    app: AppHandle,
    state: State<'_, AppState>,
    tray_actions: Vec<config::TrayAction>,
) -> Result<(), String> {
    let cfg = {
        let mut cfg = state.config.lock().await;
        cfg.tray_actions = tray_actions
            .into_iter()
            .map(|mut t| {
                t.id = config::sanitize_id(&t.id);
                t
            })
            .filter(|t| !t.id.is_empty() && !t.name.trim().is_empty())
            .collect();
        cfg.clone()
    };
    config::save(&cfg)?;
    rebuild_tray_menu(&app, &cfg)?;
    Ok(())
}

/// Builds the tray menu: quick actions + Widgets + Open/Quit.
pub(crate) fn rebuild_tray_menu(app: &AppHandle, cfg: &AppConfig) -> Result<(), String> {
    use tauri::menu::PredefinedMenuItem;
    let mk = |id: &str, label: &str| MenuItem::with_id(app, id, label, true, None::<&str>);
    let mut items: Vec<tauri::menu::MenuItem<tauri::Wry>> = Vec::new();
    for t in &cfg.tray_actions {
        items.push(mk(&format!("qa_{}", t.id), &t.name).map_err(|e| e.to_string())?);
    }
    let widgets = mk("widgets", &i18n::t("Show/hide widgets")).map_err(|e| e.to_string())?;
    let dashboard = dashboard::base_url(cfg)
        .map(|_| mk("dashboard", &i18n::t("Open Home Assistant")))
        .transpose()
        .map_err(|e| e.to_string())?;
    let open = mk("open", &i18n::t("Open Deskmate")).map_err(|e| e.to_string())?;
    let connection = cfg
        .configured
        .then(|| {
            mk(
                "connection",
                &if cfg.connection_paused {
                    i18n::t("Connect to Home Assistant")
                } else {
                    i18n::t("Disconnect from Home Assistant")
                },
            )
        })
        .transpose()
        .map_err(|e| e.to_string())?;
    let quit = mk("quit", &i18n::t("Quit")).map_err(|e| e.to_string())?;
    let sep = PredefinedMenuItem::separator(app).map_err(|e| e.to_string())?;
    let update = updates::available()
        .map(|info| {
            mk(
                "update",
                &i18n::tf(
                    "Update available: Deskmate {version}",
                    &[("version", &info.version)],
                ),
            )
        })
        .transpose()
        .map_err(|e| e.to_string())?;
    let update_sep = PredefinedMenuItem::separator(app).map_err(|e| e.to_string())?;
    let mut refs: Vec<&dyn tauri::menu::IsMenuItem<tauri::Wry>> = Vec::new();
    if let Some(update) = &update {
        refs.push(update);
        refs.push(&update_sep);
    }
    for it in &items {
        refs.push(it);
    }
    if !items.is_empty() {
        refs.push(&sep);
    }
    if let Some(dashboard) = &dashboard {
        refs.push(dashboard);
    }
    refs.push(&widgets);
    refs.push(&open);
    if let Some(connection) = &connection {
        refs.push(connection);
    }
    refs.push(&quit);
    let menu = Menu::with_items(app, &refs).map_err(|e| e.to_string())?;
    if let Some(tray) = app.tray_by_id("main-tray") {
        tray.set_menu(Some(menu)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
async fn set_sensor_enabled(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    enabled: bool,
) -> Result<(), String> {
    let cfg = {
        let mut cfg = state.config.lock().await;
        cfg.sensors_enabled.insert(id, enabled);
        cfg.clone()
    };
    config::save(&cfg)?;
    // republish discovery (add/remove entity in HA) without a full restart
    transport::refresh_entities(&app).await;
    Ok(())
}

/// The programs that get a volume slider and a mute switch in Home
/// Assistant (app_volume.rs). Names are reduced to plain executable names; a
/// path or an empty entry is refused.
#[tauri::command]
async fn set_app_volume_programs(
    app: AppHandle,
    state: State<'_, AppState>,
    programs: Vec<String>,
) -> Result<(), String> {
    let mut names = Vec::new();
    for program in programs.iter().filter(|program| !program.trim().is_empty()) {
        names.push(
            processes::normalize_name(program)
                .ok_or_else(|| format!("not a program name: {}", program.trim()))?,
        );
    }
    let names = deskmate_core::app_volume::normalize(names)?;
    let cfg = {
        let mut cfg = state.config.lock().await;
        cfg.app_volume_programs = names;
        cfg.clone()
    };
    config::save(&cfg)?;
    // Add or remove the entities in Home Assistant without a restart.
    transport::refresh_entities(&app).await;
    Ok(())
}

/// The programs the user state counts as games (user_state.rs). Names are
/// reduced to plain executable names; a path or an empty entry is refused.
#[tauri::command]
async fn set_game_programs(
    state: State<'_, AppState>,
    programs: Vec<String>,
) -> Result<(), String> {
    let mut names = Vec::new();
    for program in programs.iter().filter(|program| !program.trim().is_empty()) {
        let name = processes::normalize_name(program)
            .ok_or_else(|| format!("not a program name: {}", program.trim()))?;
        if !names.contains(&name) {
            names.push(name);
        }
    }
    if names.len() > config::MAX_GAME_PROGRAMS {
        return Err(format!("at most {} programs", config::MAX_GAME_PROGRAMS));
    }
    let cfg = {
        let mut cfg = state.config.lock().await;
        cfg.game_programs = names;
        cfg.clone()
    };
    config::save(&cfg)
}

/// Several sensors at once ("All on" / "All off" on the Sensors page), with
/// one declaration to Home Assistant instead of one per sensor.
#[tauri::command]
async fn set_sensors_enabled(
    app: AppHandle,
    state: State<'_, AppState>,
    ids: Vec<String>,
    enabled: bool,
) -> Result<(), String> {
    if ids.len() > 500 {
        return Err("too many sensors".into());
    }
    let cfg = {
        let mut cfg = state.config.lock().await;
        for id in ids {
            cfg.sensors_enabled.insert(id, enabled);
        }
        cfg.clone()
    };
    config::save(&cfg)?;
    transport::refresh_entities(&app).await;
    Ok(())
}

/// Disconnect / Connect (GitHub issue #10). Kept across restarts until the
/// user connects again.
#[tauri::command]
async fn set_connection_paused(
    app: AppHandle,
    state: State<'_, AppState>,
    paused: bool,
) -> Result<(), String> {
    let cfg = {
        let mut cfg = state.config.lock().await;
        cfg.connection_paused = paused;
        cfg.clone()
    };
    config::save(&cfg)?;
    let _ = rebuild_tray_menu(&app, &cfg);
    transport::restart(app).await;
    Ok(())
}

/// Immediate toggle of an opt-in option (like sensors) - without waiting for Save.
/// allow_input/tts_enabled: save + republish discovery (entities appear right away).
/// toast_branding: save + rebuild branding in the background.
/// launch_hidden: save only, read at the next start (GitHub issue #11).
#[tauri::command]
async fn set_feature_flag(
    app: AppHandle,
    state: State<'_, AppState>,
    flag: String,
    enabled: bool,
) -> Result<(), String> {
    let cfg = {
        let mut cfg = state.config.lock().await;
        cfg.set_feature_flag(&flag, enabled)?;
        cfg.clone()
    };
    config::save(&cfg)?;
    if flag == "toast_branding" {
        std::thread::spawn(move || notify::apply_branding(enabled));
    } else if flag == "update_check" || flag == "launch_hidden" {
        // picked up by the next daily check, or by the next start
    } else {
        // republish discovery without a restart (text TTS/type_text + presentation entities)
        transport::refresh_entities(&app).await;
    }
    Ok(())
}

#[tauri::command]
#[allow(
    clippy::too_many_arguments,
    reason = "a Tauri command: the arguments mirror the payload sent by the window"
)]
async fn add_custom_command(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    name: String,
    command: String,
    kind: Option<String>,
    num_min: Option<f64>,
    num_max: Option<f64>,
    num_step: Option<f64>,
    action: Option<String>,
    args: Option<String>,
) -> Result<(), String> {
    let id_s = config::sanitize_id(&id);
    if id_s.is_empty() || name.trim().is_empty() || command.trim().is_empty() {
        return Err("id, name and command are required".into());
    }
    let action = action.unwrap_or_else(|| "powershell".into());
    let mut kind = kind.unwrap_or_else(|| "button".into());
    if !["button", "switch", "number"].contains(&kind.as_str()) {
        return Err("kind must be button|switch|number".into());
    }
    let mut command = command.trim().to_string();
    match action.as_str() {
        "powershell" => {}
        "launch" => kind = "button".into(),
        "stop" => {
            kind = "button".into();
            command = processes::normalize_name(&command)
                .ok_or("give the program's name, e.g. notepad.exe, not a path")?;
        }
        "keys" => {
            kind = "button".into();
            keys::parse(&command)?;
        }
        _ => return Err("action must be powershell|launch|stop|keys".into()),
    }
    let cfg = {
        let mut cfg = state.config.lock().await;
        if cfg.custom_commands.iter().any(|c| c.id == id_s) {
            return Err(format!("command '{id_s}' already exists"));
        }
        cfg.custom_commands.push(config::CustomCommand {
            id: id_s,
            name: name.trim().into(),
            command,
            kind,
            num_min: num_min.unwrap_or(0.0),
            num_max: num_max.unwrap_or(100.0),
            num_step: num_step.unwrap_or(1.0),
            enabled: false,
            require_confirmation: true,
            action,
            args: args.unwrap_or_default().trim().to_string(),
        });
        cfg.clone()
    };
    config::save(&cfg)?;
    transport::refresh_entities(&app).await;
    Ok(())
}

#[tauri::command]
async fn update_custom_command_security(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    enabled: bool,
    require_confirmation: bool,
) -> Result<(), String> {
    let cfg = {
        let mut cfg = state.config.lock().await;
        let command = cfg
            .custom_commands
            .iter_mut()
            .find(|command| command.id == id)
            .ok_or_else(|| format!("unknown command: {id}"))?;
        command.enabled = enabled;
        command.require_confirmation = require_confirmation;
        cfg.clone()
    };
    config::save(&cfg)?;
    transport::refresh_entities(&app).await;
    Ok(())
}

#[tauri::command]
async fn remove_custom_command(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<(), String> {
    let cfg = {
        let mut cfg = state.config.lock().await;
        cfg.custom_commands.retain(|c| c.id != id);
        cfg.clone()
    };
    config::save(&cfg)?;
    let client = state.client.lock().await.clone();
    if let Some(client) = client {
        for (topic, payload) in discovery::remove_custom(&cfg.node_id, &id) {
            let _ = client
                .publish(topic, rumqttc::QoS::AtLeastOnce, true, payload)
                .await;
        }
    }
    if cfg.transport == "link" {
        transport::refresh_entities(&app).await;
    }
    Ok(())
}

// ---------- custom sensors (Sensors page) ----------

/// The sensors LibreHardwareMonitor offers right now, for the picker on the
/// Sensors page. Reads only; nothing is sent to Home Assistant.
#[tauri::command]
async fn list_monitor_sensors() -> Result<Vec<hardware_monitor::MonitorSensor>, String> {
    tokio::task::spawn_blocking(hardware_monitor::list)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn add_custom_sensor(
    app: AppHandle,
    state: State<'_, AppState>,
    name: String,
    kind: String,
    target: String,
    unit: Option<String>,
    interval_secs: Option<u64>,
) -> Result<(), String> {
    let id = config::sanitize_id(&name);
    if id.is_empty() || name.trim().is_empty() || target.trim().is_empty() {
        return Err("name and target are required".into());
    }
    if !custom_sensors::KINDS.contains(&kind.as_str()) {
        return Err("kind must be process|window|service|powershell|monitor".into());
    }
    let mut target = target.trim().to_string();
    if kind == "process" {
        target = processes::normalize_name(&target)
            .ok_or("give the program's name, e.g. steam.exe, not a path")?;
    }
    if kind == "monitor" && !hardware_monitor::is_identifier(&target) {
        return Err("pick a sensor from the list of the monitoring program".into());
    }
    let cfg = {
        let mut cfg = state.config.lock().await;
        if cfg.custom_sensors.iter().any(|s| s.id == id) {
            return Err(format!("a sensor named '{id}' already exists"));
        }
        cfg.custom_sensors.push(config::CustomSensor {
            id,
            name: name.trim().into(),
            // PowerShell runs code: off until reviewed, like custom commands.
            enabled: kind != "powershell",
            kind,
            target,
            unit: unit.unwrap_or_default().trim().chars().take(16).collect(),
            interval_secs: interval_secs.unwrap_or(60).clamp(30, 86_400),
        });
        cfg.clone()
    };
    config::save(&cfg)?;
    transport::refresh_entities(&app).await;
    Ok(())
}

#[tauri::command]
async fn set_custom_sensor_enabled(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    enabled: bool,
) -> Result<(), String> {
    let cfg = {
        let mut cfg = state.config.lock().await;
        let sensor = cfg
            .custom_sensors
            .iter_mut()
            .find(|s| s.id == id)
            .ok_or_else(|| format!("unknown sensor '{id}'"))?;
        sensor.enabled = enabled;
        cfg.clone()
    };
    config::save(&cfg)?;
    transport::refresh_entities(&app).await;
    Ok(())
}

#[tauri::command]
async fn remove_custom_sensor(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<(), String> {
    let cfg = {
        let mut cfg = state.config.lock().await;
        cfg.custom_sensors.retain(|s| s.id != id);
        cfg.clone()
    };
    config::save(&cfg)?;
    let client = state.client.lock().await.clone();
    if let Some(client) = client {
        for (topic, payload) in discovery::remove_custom_sensor(&cfg.node_id, &id) {
            let _ = client
                .publish(topic, rumqttc::QoS::AtLeastOnce, true, payload)
                .await;
        }
    }
    if cfg.transport == "link" {
        transport::refresh_entities(&app).await;
    }
    Ok(())
}

// ---------- CPU temperature helper (PawnIO) ----------

#[cfg(windows)]
#[tauri::command]
async fn cpu_temperature_status() -> Result<cpu_temperature::Status, String> {
    tauri::async_runtime::spawn_blocking(cpu_temperature::status)
        .await
        .map_err(|e| e.to_string())
}

#[cfg(windows)]
#[tauri::command]
async fn install_cpu_temperature_helper() -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(cpu_temperature::request_install)
        .await
        .map_err(|e| e.to_string())?
}

/// Files page: the latest transfers from the security log.
#[tauri::command]
async fn recent_file_transfers() -> Result<Vec<security::FileEvent>, String> {
    tauri::async_runtime::spawn_blocking(|| security::recent_file_events(30))
        .await
        .map_err(|e| e.to_string())
}

/// Fixed address, not taken from the page.
#[cfg(windows)]
#[tauri::command]
fn open_pawnio_site() -> Result<(), String> {
    sys_commands::launch("https://pawnio.eu/", "")
}

#[cfg(windows)]
#[tauri::command]
async fn remove_cpu_temperature_helper() -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(cpu_temperature::request_remove)
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn restart_connection(app: AppHandle) -> Result<(), String> {
    tauri::async_runtime::spawn(transport::restart(app));
    Ok(())
}

#[tauri::command]
fn test_toast() -> Result<(), String> {
    // example with buttons: a click publishes to deskmate/<node>/notify/action
    notify::show_toast(&notify::NotifyPayload {
        title: consts::TOAST_DISPLAY_NAME.into(),
        message: "Notifications work. Try the buttons below.".into(),
        image: None,
        actions: vec![
            notify::NotifyAction {
                title: "OK".into(),
                action: "test_ok".into(),
            },
            notify::NotifyAction {
                title: "Snooze".into(),
                action: "test_snooze".into(),
            },
        ],
        ..notify::NotifyPayload::default()
    })
}

#[tauri::command]
fn run_command_local(state: State<'_, AppState>, id: String) -> Result<(), String> {
    // test a command from the UI (same path as MQTT)
    if let Some(cid) = id.strip_prefix("custom_") {
        let cfg = state.config.blocking_lock().clone();
        sys_commands::run_custom(&cfg, cid, "")
    } else {
        sys_commands::run_builtin(&id, "")
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Started by the uninstaller ("Delete the application data"): clean up and
    // exit before anything else, in particular before single-instance.
    #[cfg(windows)]
    if std::env::args().any(|arg| arg == uninstall::FORGET_ARG) {
        uninstall::forget_this_computer();
        return;
    }
    // Started by the uninstaller too: removes the Deskmate service.
    #[cfg(windows)]
    if std::env::args().any(|arg| arg == uninstall::REMOVE_SERVICE_ARG) {
        std::process::exit(uninstall::remove_service());
    }
    // CPU temperature helper (cpu_temperature.rs): the elevated loop, and the
    // elevated install/remove steps started through UAC from Settings.
    #[cfg(windows)]
    if std::env::args().any(|arg| arg == cpu_temperature::HELPER_ARG) {
        cpu_temperature::run_helper();
        return;
    }
    #[cfg(windows)]
    if std::env::args().any(|arg| arg == cpu_temperature::INSTALL_ARG) {
        std::process::exit(if cpu_temperature::install().is_ok() {
            0
        } else {
            1
        });
    }
    #[cfg(windows)]
    if std::env::args().any(|arg| arg == cpu_temperature::REMOVE_ARG) {
        std::process::exit(if cpu_temperature::remove().is_ok() {
            0
        } else {
            1
        });
    }
    // Family protection (family.rs): the elevated steps from the Family page
    // and the scheduled task that starts Deskmate again.
    #[cfg(windows)]
    if let Some(code) = family::handle_elevated_args() {
        std::process::exit(code);
    }
    #[cfg(windows)]
    if std::env::args().any(|arg| arg == family::WATCHDOG_ARG) {
        family::run_watchdog();
        return;
    }
    // Windows starts the registered toast activator as a COM local server when a
    // notification is activated. Deskmate handles button clicks over its URL
    // protocol instead, so such a launch must not turn into a second app window.
    #[cfg(windows)]
    if std::env::args().any(|arg| {
        arg.eq_ignore_ascii_case(consts::TOAST_ACTIVATED_ARG)
            || arg.eq_ignore_ascii_case("-Embedding")
    }) && !std::env::args().any(|arg| notify::is_action_url(&arg))
    {
        return;
    }

    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    let cfg = config::load();
    i18n::set_language(&cfg.language);
    #[cfg(windows)]
    let launch_hidden = cfg.launch_hidden
        || std::env::args().any(|arg| arg == family::HIDDEN_ARG)
        || updates::restarted_hidden(&cfg);
    // Without a tray to come back from, a hidden window could not be opened.
    #[cfg(target_os = "linux")]
    let launch_hidden =
        (cfg.launch_hidden || updates::restarted_hidden(&cfg)) && platform::capabilities().tray;
    let toast_branding = cfg.toast_branding;

    tauri::Builder::default()
        // single-instance MUST be first: when a toast button click launches
        // deskmate:action?name=..., this process forwards the URL to the running app
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            let mut toast_click = false;
            for arg in &argv {
                if notify::is_action_url(arg) {
                    toast_click = true;
                }
                if let Some(action) = notify::redeem_action_url(arg) {
                    let _ = app.state::<AppState>().action_tx.send(action);
                }
                if updates::handle_link(app, arg) {
                    toast_click = true;
                }
            }
            // Started again from Start or the desktop while already running in
            // the tray: show the window instead of doing nothing. The family
            // watchdog starts it hidden and must not pop the window up.
            #[cfg(windows)]
            let watchdog = argv.iter().any(|arg| arg == family::HIDDEN_ARG);
            #[cfg(not(windows))]
            let watchdog = false;
            if !toast_click && !watchdog {
                actions::show_main_window(app);
            }
        }))
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        // Driven from Rust only (the updates module): the window has no permission
        // for the plugin's own commands.
        .plugin(tauri_plugin_updater::Builder::new().build())
        // global hotkeys: a single handler, dispatch based on config (hotkeys.rs)
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state() == tauri_plugin_global_shortcut::ShortcutState::Pressed {
                        hotkeys::on_shortcut(app, shortcut);
                    }
                })
                .build(),
        )
        .manage(AppState::new(cfg))
        .setup(move |app| {
            // Toast branding (AUMID + Start Menu shortcut) in the background - doesn't block startup.
            // If it fails or is disabled, toasts carry the PowerShell AUMID instead.
            std::thread::spawn(move || notify::apply_branding(toast_branding));

            // deskmate scheme: for toast buttons (click -> deskmate:action?name=...)
            notify::register_protocol();
            std::thread::spawn(notify::cleanup_temp_images);
            // when the app was launched directly from a protocol URL (wasn't already running)
            {
                let st = app.state::<AppState>();
                // A fresh process has issued no tokens, so a click on a toast
                // from an earlier run is rejected here by design.
                for arg in std::env::args() {
                    if let Some(action) = notify::redeem_action_url(&arg) {
                        let _ = st.action_tx.send(action);
                    }
                }
            }

            // drain toast actions (button click) -> publish to MQTT
            {
                let handle = app.handle().clone();
                let rx = app
                    .state::<AppState>()
                    .action_rx
                    .try_lock()
                    .ok()
                    .and_then(|mut g| g.take());
                if let Some(mut rx) = rx {
                    tauri::async_runtime::spawn(async move {
                        while let Some(action) = rx.recv().await {
                            // Deskmate's own button: it asks Windows for an
                            // administrator, and nothing goes to Home
                            // Assistant.
                            #[cfg(windows)]
                            if action == family::LOCAL_TIME_ACTION {
                                if let Err(error) = family::add_local_time(&handle).await {
                                    log::info!("extra time on this computer: {error}");
                                }
                                continue;
                            }
                            transport::publish_action(&handle, &action).await;
                        }
                    });
                }
            }

            // tray: quick actions (configurable) + widgets + Open/Quit;
            // closing the window = hiding to the tray
            let open = MenuItem::with_id(app, "open", "Open Deskmate", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open, &quit])?;
            let tray = TrayIconBuilder::with_id("main-tray")
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("Deskmate")
                .menu(&menu)
                .show_menu_on_left_click(true)
                .on_menu_event(|app, event| {
                    let id = event.id.as_ref().to_string();
                    match id.as_str() {
                        "open" => actions::show_main_window(app),
                        "update" => updates::on_tray_click(app),
                        "widgets" => actions::toggle_widget_window(app),
                        "dashboard" => {
                            let app = app.clone();
                            tauri::async_runtime::spawn(async move {
                                if let Err(e) = dashboard::open(&app, "").await {
                                    log::warn!("dashboard: {e}");
                                }
                            });
                        }
                        "connection" => {
                            let app = app.clone();
                            tauri::async_runtime::spawn(async move {
                                let paused = {
                                    let state = app.state::<AppState>();
                                    let cfg = state.config.lock().await;
                                    !cfg.connection_paused
                                };
                                let state = app.state::<AppState>();
                                if let Err(e) =
                                    set_connection_paused(app.clone(), state, paused).await
                                {
                                    log::warn!("connection toggle: {e}");
                                }
                                let _ = tauri::Emitter::emit(&app, "deskmate://config", ());
                            });
                        }
                        "quit" => farewell::quit(app),
                        _ => {
                            // quick action: qa_<id> -> execute the ActionSpec from config
                            if let Some(qa_id) = id.strip_prefix("qa_").map(|s| s.to_string()) {
                                let app = app.clone();
                                tauri::async_runtime::spawn(async move {
                                    let spec = {
                                        let st = app.state::<AppState>();
                                        let cfg = st.config.lock().await;
                                        cfg.tray_actions
                                            .iter()
                                            .find(|t| t.id == qa_id)
                                            .map(|t| t.action.clone())
                                    };
                                    if let Some(spec) = spec {
                                        actions::execute(&app, &spec, &qa_id).await;
                                    }
                                });
                            }
                        }
                    }
                });
            #[cfg(windows)]
            tray.build(app)?;
            // A desktop without an AppIndicator host shows no tray: the
            // window then stays the way back in (platform.rs).
            #[cfg(target_os = "linux")]
            if let Err(error) = tray.build(app) {
                log::warn!("no tray icon: {error}");
                platform::tray_failed();
            }

            // tray menu with quick actions from config + hotkey registration
            {
                let handle = app.handle().clone();
                tauri::async_runtime::spawn(async move {
                    let cfg = handle.state::<AppState>().config.lock().await.clone();
                    let _ = rebuild_tray_menu(&handle, &cfg);
                    let _ = hotkeys::register_all(&handle).await;
                });
            }

            if launch_hidden {
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.hide();
                }
            } else {
                actions::show_main_window(app.handle());
            }

            updates::spawn(app.handle().clone());
            autostart::reconcile(app.handle());
            #[cfg(windows)]
            family::spawn(app.handle().clone());
            #[cfg(windows)]
            streamdeck::init(app.handle());
            // bye before sleep, sign-out and shutdown; reconnect on wake-up
            #[cfg(windows)]
            power_events::spawn(app.handle().clone());
            // the clicks on notification buttons (linux/notify.rs)
            #[cfg(target_os = "linux")]
            linux::start(app.handle());

            // start the selected transport if configured
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(transport::restart(handle));
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                // Without a tray, closing the main window quits: hidden, it
                // could not be opened again.
                if window.label() == "main" && !platform::capabilities().tray {
                    api.prevent_close();
                    farewell::quit(window.app_handle());
                    return;
                }
                // closing = minimize to the tray (app keeps running in the background)
                let _ = window.hide();
                api.prevent_close();
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_config,
            save_config,
            get_snapshot,
            set_sensor_enabled,
            set_sensors_enabled,
            set_connection_paused,
            set_feature_flag,
            add_custom_command,
            update_custom_command_security,
            remove_custom_command,
            restart_connection,
            test_toast,
            run_command_local,
            set_ha_api,
            ha_ping,
            update_hotkeys,
            update_widgets,
            widget_states,
            widget_toggle,
            toggle_widget_window,
            update_tray_actions,
            updates::check_updates_now,
            updates::open_update_page,
            updates::install_update_now,
            updates::postpone_update,
            updates::set_update_mode,
            autostart::get_start_with_windows,
            autostart::set_start_with_windows,
            add_custom_sensor,
            set_game_programs,
            set_app_volume_programs,
            list_monitor_sensors,
            set_custom_sensor_enabled,
            remove_custom_sensor,
            dashboard::open_dashboard,
            #[cfg(windows)]
            cpu_temperature_status,
            #[cfg(windows)]
            install_cpu_temperature_helper,
            #[cfg(windows)]
            remove_cpu_temperature_helper,
            #[cfg(windows)]
            open_pawnio_site,
            #[cfg(windows)]
            family::get_family,
            #[cfg(windows)]
            family::set_family,
            #[cfg(windows)]
            family::add_local_screen_time,
            #[cfg(windows)]
            family::protect_family_account,
            #[cfg(windows)]
            family::unprotect_family_account,
            recent_file_transfers,
            #[cfg(windows)]
            streamdeck::streamdeck_status,
            #[cfg(windows)]
            streamdeck::set_streamdeck_enabled,
            #[cfg(windows)]
            streamdeck::install_streamdeck_plugin,
            #[cfg(windows)]
            streamdeck::remove_streamdeck_plugin,
            platform::platform_capabilities,
            service::service_status,
            service::set_up_service,
            service::remove_service
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
