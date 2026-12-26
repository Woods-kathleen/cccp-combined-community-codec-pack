//! Windows registry read helpers for Cccp Combined Community Codec Pack.

pub const APP_KEY: &str = "Software\\Cccp\\Cccp Combined Community Codec Pack";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Cccp Combined Community Codec Pack";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Cccp Combined Community Codec Pack") },
        RegValue { name: "Version",     value: String::from("v2.0.0") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Cccp Combined Community Codec Pack") },
        RegValue { name: "Publisher",       value: String::from("Cccp") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Cccp Combined Community Codec Pack\\uninstall.exe\"") },
    ]
}
