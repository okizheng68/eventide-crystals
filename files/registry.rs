//! Windows registry read helpers for Eventide Crystals.

pub const APP_KEY: &str = "Software\\Eventide\\Eventide Crystals";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Eventide Crystals";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Eventide Crystals") },
        RegValue { name: "Version",     value: String::from("v4.4.17") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Eventide Crystals") },
        RegValue { name: "Publisher",       value: String::from("Eventide") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Eventide Crystals\\uninstall.exe\"") },
    ]
}
