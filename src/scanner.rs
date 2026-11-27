use crate::models::GameEntry;
use std::{fs, io, path::{Path, PathBuf}};

pub fn ensure_games_directory(path: &Path) -> io::Result<()> {
    fs::create_dir_all(path)
}

pub fn scan_games(path: &Path) -> io::Result<Vec<GameEntry>> {
    ensure_games_directory(path)?;
    let mut games = Vec::new();

    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let folder = entry.path();
        if !folder.is_dir() {
            continue;
        }

        let folder_name = folder
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("Unnamed Game")
            .trim()
            .to_string();

        let title = read_name_file(&folder).unwrap_or_else(|| {
            if folder_name.is_empty() { "Unnamed Game".to_string() } else { folder_name }
        });

        let icon = {
            let candidate = folder.join("icon.png");
            candidate.is_file().then_some(candidate)
        };

        games.push(GameEntry { title, folder, icon });
    }

    games.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
    Ok(games)
}

fn read_name_file(folder: &Path) -> Option<String> {
    let text = fs::read_to_string(folder.join(".name")).ok()?;
    text.lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(ToOwned::to_owned)
}

pub fn default_games_directory() -> PathBuf {
    std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("Games")
}
