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


/// Minimal base64 decoder for the share-card PNG payload (avoids an extra
/// crate for one call site). Rejects anything that is not valid base64.
fn decode_base64(input: &str) -> Result<Vec<u8>, String> {
    fn val(c: u8) -> Result<u32, String> {
        match c {
            b'A'..=b'Z' => Ok((c - b'A') as u32),
            b'a'..=b'z' => Ok((c - b'a' + 26) as u32),
            b'0'..=b'9' => Ok((c - b'0' + 52) as u32),
            b'+' => Ok(62),
            b'/' => Ok(63),
            _ => Err("invalid base64".to_string()),
        }
    }
    let bytes: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    let mut out = Vec::with_capacity(bytes.len() * 3 / 4);
    for chunk in bytes.chunks(4) {
        if chunk.len() < 2 {
            return Err("invalid base64".to_string());
        }
        let mut vals = [0u32; 4];
        let mut pad = 0usize;
        for (i, &c) in chunk.iter().enumerate() {
            if c == b'=' {
                pad += 1;
            } else {
                vals[i] = val(c)?;
            }
        }
        let n = (vals[0] << 18) | (vals[1] << 12) | (vals[2] << 6) | vals[3];
        out.push((n >> 16) as u8);
        if pad < 2 && chunk.len() > 2 {
            out.push((n >> 8) as u8);
        }
        if pad < 1 && chunk.len() > 3 {
            out.push(n as u8);
        }
    }
    Ok(out)
}

/// Save a share-card PNG through the native save dialog so the player picks
/// the location (the WebView default download gave no feedback). Returns the
/// chosen path, or `None` when the player cancels the dialog.
#[tauri::command]
async fn save_png(
    app: tauri::AppHandle,
    file_name: String,
    base64: String,
) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    let bytes = decode_base64(&base64)?;
    if bytes.len() < 8 || &bytes[..8] != b"\x89PNG\r\n\x1a\n" {
        return Err("not a PNG".to_string());
    }
    let picked = app
        .dialog()
        .file()
        .set_file_name(&file_name)
        .add_filter("PNG", &["png"])
        .blocking_save_file();
    let Some(file_path) = picked else {
        return Ok(None);
    };
    let path = file_path
        .into_path()
        .map_err(|e| format!("bad save path: {e}"))?;
    fs::write(&path, &bytes).map_err(|e| format!("cannot write PNG: {e}"))?;
    Ok(Some(path.display().to_string()))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![read_save, write_save, save_png])
        .run(tauri::generate_context!())
        .expect("error while running Element Synthesis");
}
