// Abertura de arquivos, pastas e URLs pelo sistema operacional.
//
// Cada helper tem tres variantes por plataforma. O CI so compila a
// variante Windows, entao um erro nas variantes macOS/Linux passa
// despercebido ate alguem buildar naquela plataforma: ao mexer
// aqui, altere sempre as tres.
use std::path::{Path, PathBuf};
use std::process::Command;

#[tauri::command]
pub(crate) fn open_file_location(file_path: String) -> Result<(), String> {
    let path = PathBuf::from(file_path);

    if !path.exists() {
        return Err("Arquivo nao encontrado.".to_string());
    }

    open_path_in_file_manager(&path)
}

#[tauri::command]
pub(crate) fn open_external_url(url: String) -> Result<(), String> {
    let normalized_url = url.trim();
    let lower_url = normalized_url.to_ascii_lowercase();

    if normalized_url.is_empty() || normalized_url.chars().any(char::is_control) {
        return Err("URL invalida.".to_string());
    }

    if !lower_url.starts_with("https://")
        && !lower_url.starts_with("http://")
        && !lower_url.starts_with("mailto:")
    {
        return Err("Apenas links http, https e mailto podem ser abertos.".to_string());
    }

    open_url_with_system(normalized_url)
}

#[cfg(target_os = "windows")]
fn open_url_with_system(url: &str) -> Result<(), String> {
    Command::new("rundll32")
        .arg("url.dll,FileProtocolHandler")
        .arg(url)
        .spawn()
        .map(|_| ())
        .map_err(|error| error.to_string())
}

#[cfg(target_os = "macos")]
fn open_url_with_system(url: &str) -> Result<(), String> {
    Command::new("open")
        .arg(url)
        .spawn()
        .map(|_| ())
        .map_err(|error| error.to_string())
}

#[cfg(all(unix, not(target_os = "macos")))]
fn open_url_with_system(url: &str) -> Result<(), String> {
    Command::new("xdg-open")
        .arg(url)
        .spawn()
        .map(|_| ())
        .map_err(|error| error.to_string())
}

#[cfg(target_os = "windows")]
pub(crate) fn open_file_with_system(path: &Path) -> Result<(), String> {
    Command::new("rundll32")
        .arg("url.dll,FileProtocolHandler")
        .arg(path)
        .spawn()
        .map(|_| ())
        .map_err(|error| error.to_string())
}

#[cfg(target_os = "macos")]
pub(crate) fn open_file_with_system(path: &Path) -> Result<(), String> {
    Command::new("open")
        .arg(path)
        .spawn()
        .map(|_| ())
        .map_err(|error| error.to_string())
}

#[cfg(all(unix, not(target_os = "macos")))]
pub(crate) fn open_file_with_system(path: &Path) -> Result<(), String> {
    Command::new("xdg-open")
        .arg(path)
        .spawn()
        .map(|_| ())
        .map_err(|error| error.to_string())
}

#[cfg(target_os = "windows")]
pub(crate) fn open_path_in_file_manager(path: &Path) -> Result<(), String> {
    let target_path = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let mut command = Command::new("explorer");

    if target_path.is_dir() {
        command.arg(&target_path);
    } else {
        // Explorer espera `/select,` separado do caminho quando o path precisa de
        // aspas; um unico argumento com tudo junto pode abrir uma pasta incorreta.
        command.arg("/select,").arg(&target_path);
    }

    command
        .spawn()
        .map(|_| ())
        .map_err(|error| error.to_string())
}

#[cfg(target_os = "macos")]
pub(crate) fn open_path_in_file_manager(path: &Path) -> Result<(), String> {
    Command::new("open")
        .arg("-R")
        .arg(path)
        .spawn()
        .map(|_| ())
        .map_err(|error| error.to_string())
}

#[cfg(all(unix, not(target_os = "macos")))]
pub(crate) fn open_path_in_file_manager(path: &Path) -> Result<(), String> {
    let folder = path.parent().unwrap_or(path);
    Command::new("xdg-open")
        .arg(folder)
        .spawn()
        .map(|_| ())
        .map_err(|error| error.to_string())
}
