//! Element Synthesis （元素合成：从氢到宇宙） desktop shell.
//!
//! The game itself is the single-file web build in `../../dist/index.html`
//! (synced from the repository-root `index.html`). This crate only opens
//! the window and exposes two commands for file-based saves so the save
//! can live in the OS app-data directory instead of WebView localStorage.
//! See `../../SAVE.md` for the rationale and the frontend bridge snippet.

use std::fs;
use std::path::PathBuf;

use tauri::Manager;

/// File name of the save inside the app-data directory.
/// Steam Auto-Cloud should be pointed at this file (see SAVE.md).
const SAVE_FILE_NAME: &str = "save.json";

/// Resolve `<app-data-dir>/save.json`, creating the directory if needed.
///
/// `app_data_dir` follows the bundle identifier
/// (`com.cgrjfk.element-synthesis`), e.g.:
/// - Windows: `%APPDATA%\com.cgrjfk.element-synthesis\save.json`
/// - macOS:   `~/Library/Application Support/com.cgrjfk.element-synthesis/save.json`
/// - Linux:   `~/.local/share/com.cgrjfk.element-synthesis/save.json`
fn save_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("cannot resolve app data dir: {e}"))?;
    fs::create_dir_all(&dir).map_err(|e| format!("cannot create app data dir: {e}"))?;
    Ok(dir.join(SAVE_FILE_NAME))
}

/// Read the save file. Returns `Ok(None)` when no save exists yet
/// (first launch), so the frontend can fall back to localStorage.
#[tauri::command]
fn read_save(app: tauri::AppHandle) -> Result<Option<String>, String> {
    let path = save_path(&app)?;
    match fs::read_to_string(&path) {
        Ok(contents) => Ok(Some(contents)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("cannot read save file: {e}")),
    }
}

/// Write the save file atomically: write to a sibling temp file first,
/// then rename over `save.json`, so a crash mid-write cannot truncate
/// the previous save. The frontend passes the same JSON string it would
/// otherwise store under the `yuan-su-he-cheng-v2` localStorage key.
#[tauri::command]
fn write_save(app: tauri::AppHandle, contents: String) -> Result<(), String> {
    // Reject non-JSON early so a frontend bug cannot persist garbage
    // that the loader would later treat as a corrupt save.
    serde_json::from_str::<serde_json::Value>(&contents)
        .map_err(|e| format!("refusing to write non-JSON save: {e}"))?;

    let path = save_path(&app)?;
    let tmp_path = path.with_extension("json.tmp");
    fs::write(&tmp_path, contents).map_err(|e| format!("cannot write save file: {e}"))?;
    fs::rename(&tmp_path, &path).map_err(|e| format!("cannot finalize save file: {e}"))?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![read_save, write_save])
        .run(tauri::generate_context!())
        .expect("error while running Element Synthesis");
}
