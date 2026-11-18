//! Windows registry read helpers for Franzis Sharpen Projects 5.

pub const APP_KEY: &str = "Software\\Franzis\\Franzis Sharpen Projects 5";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Franzis Sharpen Projects 5";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Franzis Sharpen Projects 5") },
        RegValue { name: "Version",     value: String::from("v3.5.22") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Franzis Sharpen Projects 5") },
        RegValue { name: "Publisher",       value: String::from("Franzis") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Franzis Sharpen Projects 5\\uninstall.exe\"") },
    ]
}
