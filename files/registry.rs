//! Windows registry read helpers for Dassault Geovia Gems 2024.

pub const APP_KEY: &str = "Software\\Dassault\\Dassault Geovia Gems 2024";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Dassault Geovia Gems 2024";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Dassault Geovia Gems 2024") },
        RegValue { name: "Version",     value: String::from("v2.4.7") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Dassault Geovia Gems 2024") },
        RegValue { name: "Publisher",       value: String::from("Dassault") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Dassault Geovia Gems 2024\\uninstall.exe\"") },
    ]
}
