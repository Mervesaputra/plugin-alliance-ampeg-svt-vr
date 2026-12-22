//! Windows registry read helpers for Plugin Alliance Ampeg Svt Vr.

pub const APP_KEY: &str = "Software\\Plugin\\Plugin Alliance Ampeg Svt Vr";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Plugin Alliance Ampeg Svt Vr";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Plugin Alliance Ampeg Svt Vr") },
        RegValue { name: "Version",     value: String::from("v3.3.4") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Plugin Alliance Ampeg Svt Vr") },
        RegValue { name: "Publisher",       value: String::from("Plugin") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Plugin Alliance Ampeg Svt Vr\\uninstall.exe\"") },
    ]
}
