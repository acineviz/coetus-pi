use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct GameEntry {
    pub title: String,
    pub folder: PathBuf,
    pub icon: Option<PathBuf>,
}

impl GameEntry {
    pub fn launch_file(&self) -> Option<PathBuf> {
        let candidates = [".launch", "launch.sh", "launch"];
        candidates
            .iter()
            .map(|name| self.folder.join(name))
            .find(|path| path.is_file())
    }
}
