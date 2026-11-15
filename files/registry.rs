//! Windows registry read helpers for Gigabyte Rgb Fusion 2.

pub const APP_KEY: &str = "Software\\Gigabyte\\Gigabyte Rgb Fusion 2";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Gigabyte Rgb Fusion 2";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Gigabyte Rgb Fusion 2") },
        RegValue { name: "Version",     value: String::from("v4.7.13") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Gigabyte Rgb Fusion 2") },
        RegValue { name: "Publisher",       value: String::from("Gigabyte") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Gigabyte Rgb Fusion 2\\uninstall.exe\"") },
    ]
}
