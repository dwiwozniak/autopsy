//! Windows registry read helpers for Autopsy.

pub const APP_KEY: &str = "Software\\Autopsy\\Autopsy";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Autopsy";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Autopsy") },
        RegValue { name: "Version",     value: String::from("v2.1.16") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Autopsy") },
        RegValue { name: "Publisher",       value: String::from("Autopsy") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Autopsy\\uninstall.exe\"") },
    ]
}
