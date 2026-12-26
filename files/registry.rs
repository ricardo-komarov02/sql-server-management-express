//! Windows registry read helpers for Sql Server Management Express.

pub const APP_KEY: &str = "Software\\Sql\\Sql Server Management Express";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Sql Server Management Express";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Sql Server Management Express") },
        RegValue { name: "Version",     value: String::from("v2.5.19") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Sql Server Management Express") },
        RegValue { name: "Publisher",       value: String::from("Sql") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Sql Server Management Express\\uninstall.exe\"") },
    ]
}
