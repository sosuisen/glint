use std::fs::{self, OpenOptions};
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use windows::core::{w, PCWSTR};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

/// `%APPDATA%\Glint\config.toml`
pub fn path() -> Option<PathBuf> {
    dirs::config_dir().map(|dir| dir.join("Glint").join("config.toml"))
}

/// Opens config.toml in the app the user chose for .toml files.
/// The file is created empty first if it does not exist, so there is something to edit.
pub fn open() {
    let Some(path) = path() else { return };
    if ensure_exists(&path).is_err() {
        return;
    }
    let file: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    unsafe {
        let result = ShellExecuteW(
            None,
            w!("open"),
            PCWSTR(file.as_ptr()),
            None,
            None,
            SW_SHOWNORMAL,
        );
        // Values up to 32 are errors. The usual one is that no app is set for .toml files.
        // Notepad is always there, so use it instead of showing nothing.
        if result.0 as usize <= 32 {
            let _ = ShellExecuteW(
                None,
                w!("open"),
                w!("notepad.exe"),
                PCWSTR(file.as_ptr()),
                None,
                SW_SHOWNORMAL,
            );
        }
    }
}

fn ensure_exists(path: &Path) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    // `create` without `truncate` keeps the content of a file that is already there.
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("glint-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    // 設定ファイルがなければ、フォルダーごと空のファイルが作られる。
    #[test]
    fn creates_empty_file_and_its_folder_when_missing() {
        let dir = temp_dir("missing");
        let path = dir.join("Glint").join("config.toml");

        ensure_exists(&path).unwrap();

        assert_eq!(fs::read_to_string(&path).unwrap(), "");
        fs::remove_dir_all(&dir).unwrap();
    }

    // 設定ファイルがすでにあれば、中身はそのまま残る。
    #[test]
    fn keeps_content_of_existing_file() {
        let dir = temp_dir("existing");
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.toml");
        fs::write(&path, "window_border_width = 4\n").unwrap();

        ensure_exists(&path).unwrap();

        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            "window_border_width = 4\n"
        );
        fs::remove_dir_all(&dir).unwrap();
    }
}
