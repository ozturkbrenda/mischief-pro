//! Windows registry read helpers for Mischief Pro.

pub const APP_KEY: &str = "Software\\Mischief\\Mischief Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Mischief Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Mischief Pro") },
        RegValue { name: "Version",     value: String::from("v2.6.3") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Mischief Pro") },
        RegValue { name: "Publisher",       value: String::from("Mischief") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Mischief Pro\\uninstall.exe\"") },
    ]
}
