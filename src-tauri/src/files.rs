use std::{fs, path::Path, path::PathBuf};
use tauri::AppHandle;
use tauri_plugin_dialog::DialogExt;

/// Asks where to save. `None` means the user cancelled.
/// Call only from async commands, never on the main thread.
pub fn ask_save_path(app: &AppHandle, name: &str, kind: &str) -> Option<PathBuf> {
    app.dialog()
        .file()
        .set_file_name(name)
        .add_filter(kind.to_uppercase(), &[kind])
        .blocking_save_file()?
        .into_path()
        .ok()
}

pub fn ask_open_path(app: &AppHandle, kind: &str) -> Option<PathBuf> {
    app.dialog()
        .file()
        .add_filter(kind.to_uppercase(), &[kind])
        .blocking_pick_file()?
        .into_path()
        .ok()
}

/// Writes a temporary file first, so a failure never leaves half a file behind.
pub fn write_safely(path: &Path, contents: &str) -> Result<(), String> {
    let temporary = path.with_extension("part");
    fs::write(&temporary, contents)
        .and_then(|()| fs::rename(&temporary, path))
        .map_err(|error| format!("The file could not be saved: {error}"))
}
