//! Windows registry read helpers for Toontrack Ezdrummer 4.

pub const APP_KEY: &str = "Software\\Toontrack\\Toontrack Ezdrummer 4";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Toontrack Ezdrummer 4";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Toontrack Ezdrummer 4") },
        RegValue { name: "Version",     value: String::from("v4.5.28") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Toontrack Ezdrummer 4") },
        RegValue { name: "Publisher",       value: String::from("Toontrack") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Toontrack Ezdrummer 4\\uninstall.exe\"") },
    ]
}
