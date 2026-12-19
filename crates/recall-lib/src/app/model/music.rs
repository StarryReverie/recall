use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Music {
    pub path: PathBuf,
    pub metadata: MusicMetadata,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MusicMetadata {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub length_secs: u64,
}
