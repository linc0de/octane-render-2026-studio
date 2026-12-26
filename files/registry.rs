//! Windows registry read helpers for Octane Render 2026 Studio.

pub const APP_KEY: &str = "Software\\Octane\\Octane Render 2026 Studio";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Octane Render 2026 Studio";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Octane Render 2026 Studio") },
        RegValue { name: "Version",     value: String::from("v4.0.21") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Octane Render 2026 Studio") },
        RegValue { name: "Publisher",       value: String::from("Octane") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Octane Render 2026 Studio\\uninstall.exe\"") },
    ]
}
