//! Windows registry read helpers for Vector Canoe.

pub const APP_KEY: &str = "Software\\Vector\\Vector Canoe";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Vector Canoe";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Vector Canoe") },
        RegValue { name: "Version",     value: String::from("v3.2.5") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Vector Canoe") },
        RegValue { name: "Publisher",       value: String::from("Vector") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Vector Canoe\\uninstall.exe\"") },
    ]
}
