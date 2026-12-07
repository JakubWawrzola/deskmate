//! The screen layout as a select entity: the four modes of the Windows+P
//! menu. Windows keeps the layout as a "topology" (one of four ids) next to
//! the full path and mode lists, and `SetDisplayConfig` switches to a
//! topology without touching the resolutions or the positions that Windows
//! remembers for it, which is what the menu does too.

#![cfg_attr(
    not(windows),
    allow(
        dead_code,
        reason = "the screen layout is read and set through the Windows display API"
    )
)]

/// Entity key of the select.
pub const KEY: &str = "display_layout";

/// The options Home Assistant offers, named as the Windows+P menu names them.
pub const OPTIONS: [&str; 4] = [
    "PC screen only",
    "Duplicate",
    "Extend",
    "Second screen only",
];

/// Values of `DISPLAYCONFIG_TOPOLOGY_ID`, in the order of `OPTIONS`.
const TOPOLOGY_IDS: [i32; 4] = [1, 2, 4, 8];

/// The topology id of an option, None for text that is not one of them.
fn topology_of(option: &str) -> Option<i32> {
    let option = option.trim();
    OPTIONS
        .iter()
        .position(|candidate| *candidate == option)
        .map(|index| TOPOLOGY_IDS[index])
}

/// The option of a topology id, None for an id Windows does not use for the
/// four modes (for example 0 when it has not answered).
fn option_of(topology: i32) -> Option<&'static str> {
    TOPOLOGY_IDS
        .iter()
        .position(|candidate| *candidate == topology)
        .map(|index| OPTIONS[index])
}

/// Adds the current layout to the sensor values when the select is on.
pub fn collect(
    cfg: &crate::config::AppConfig,
    out: &mut std::collections::HashMap<String, String>,
) {
    if !crate::sensors::is_enabled(cfg, KEY) {
        return;
    }
    if let Some(option) = current().and_then(option_of) {
        out.insert(KEY.into(), option.into());
    }
}

/// Switches to the layout Home Assistant picked.
pub fn set(option: &str) -> Result<(), String> {
    let topology = topology_of(option).ok_or_else(|| format!("unknown screen layout: {option}"))?;
    apply(topology)
}

#[cfg(windows)]
fn current() -> Option<i32> {
    use windows::Win32::Devices::Display::{
        GetDisplayConfigBufferSizes, QueryDisplayConfig, DISPLAYCONFIG_MODE_INFO,
        DISPLAYCONFIG_PATH_INFO, DISPLAYCONFIG_TOPOLOGY_ID, QDC_DATABASE_CURRENT,
    };
    use windows::Win32::Foundation::ERROR_SUCCESS;

    let mut path_count = 0u32;
    let mut mode_count = 0u32;
    // SAFETY: both counts are valid out-pointers for the call.
    let sizes = unsafe {
        GetDisplayConfigBufferSizes(QDC_DATABASE_CURRENT, &mut path_count, &mut mode_count)
    };
    if sizes != ERROR_SUCCESS {
        return None;
    }
    // SAFETY: the two structures are plain data, valid when zeroed.
    let mut paths =
        vec![unsafe { std::mem::zeroed::<DISPLAYCONFIG_PATH_INFO>() }; path_count as usize];
    let mut modes =
        vec![unsafe { std::mem::zeroed::<DISPLAYCONFIG_MODE_INFO>() }; mode_count as usize];
    let mut topology = DISPLAYCONFIG_TOPOLOGY_ID(0);
    // SAFETY: the buffers hold `path_count` and `mode_count` elements, as the
    // counts passed in say, and `topology` is a valid out-pointer.
    let queried = unsafe {
        QueryDisplayConfig(
            QDC_DATABASE_CURRENT,
            &mut path_count,
            paths.as_mut_ptr(),
            &mut mode_count,
            modes.as_mut_ptr(),
            Some(&mut topology),
        )
    };
    (queried == ERROR_SUCCESS).then_some(topology.0)
}

#[cfg(windows)]
fn apply(topology: i32) -> Result<(), String> {
    use windows::Win32::Devices::Display::{
        SetDisplayConfig, SDC_APPLY, SDC_TOPOLOGY_CLONE, SDC_TOPOLOGY_EXTEND,
        SDC_TOPOLOGY_EXTERNAL, SDC_TOPOLOGY_INTERNAL,
    };

    let flag = match topology {
        1 => SDC_TOPOLOGY_INTERNAL,
        2 => SDC_TOPOLOGY_CLONE,
        4 => SDC_TOPOLOGY_EXTEND,
        8 => SDC_TOPOLOGY_EXTERNAL,
        _ => return Err("unknown screen layout".into()),
    };
    // SAFETY: with no path and mode lists SetDisplayConfig reads nothing but
    // the flags.
    let code = unsafe { SetDisplayConfig(None, None, SDC_APPLY | flag) };
    if code == 0 {
        Ok(())
    } else {
        Err(format!(
            "Windows did not switch the screen layout (error {code}); it needs a second screen, and it fails while the session is locked"
        ))
    }
}

#[cfg(not(windows))]
fn current() -> Option<i32> {
    None
}

#[cfg(not(windows))]
fn apply(_topology: i32) -> Result<(), String> {
    Err("windows only".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_option_maps_to_its_topology_and_back() {
        for option in OPTIONS {
            let topology = topology_of(option).unwrap();
            assert_eq!(option_of(topology), Some(option));
        }
        assert_eq!(topology_of("Extend"), Some(4));
        assert_eq!(topology_of(" Duplicate "), Some(2));
    }

    #[test]
    fn text_that_is_no_option_is_refused() {
        assert_eq!(topology_of(""), None);
        assert_eq!(topology_of("extend"), None);
        assert_eq!(topology_of("Extend; calc"), None);
        assert_eq!(option_of(0), None);
        assert_eq!(option_of(3), None);
        assert!(set("Triple").is_err());
    }
}
