//! Windows registry read helpers for Ohm Studio Pro.

pub const APP_KEY: &str = "Software\\Ohm\\Ohm Studio Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ohm Studio Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ohm Studio Pro") },
        RegValue { name: "Version",     value: String::from("v4.4.10") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ohm Studio Pro") },
        RegValue { name: "Publisher",       value: String::from("Ohm") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ohm Studio Pro\\uninstall.exe\"") },
    ]
}
