use std::fmt;

use crate::database::{
    content_folder::ContentFolder, torrent::TorrentStatus, torrent_content_file::TorrentContentFile,
};

/// An abstraction that represents all entities displayed as files or folders in the front end
#[derive(Clone, Debug)]
pub struct ContentPresenter {
    /// Icon for the line that describes a file or folder
    pub icon: String,
    /// element name
    pub name: String,
    /// database ID (not uniq because ContentPresenter represent multiple table)
    pub id: u64,
    /// The element represented by this ContentFolder content
    pub content_type: ContentType,
    /// TorrentStatus when content_type is an TorrentContentFile
    pub status: Option<TorrentStatus>,
    /// Element is selected when you select file to download
    pub selected: Option<bool>,
    /// internal ID (Uniq ID)
    pub presenter_id: String,
}

/// All struct that can be a ContentFolder
#[derive(Clone, Debug, Copy)]
pub enum ContentType {
    ContentFolder,
    TorrentContent,
    TorrentContentFile,
}

impl ContentType {
    pub fn icon(&self) -> &'static str {
        match self {
            Self::ContentFolder => "folder",
            Self::TorrentContentFile | Self::TorrentContent => "file",
        }
    }
}

impl fmt::Display for ContentType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let value = match self {
            Self::ContentFolder => "ContentFolder",
            Self::TorrentContent => "TorrentContent",
            Self::TorrentContentFile => "TorrentContentFile",
        };
        write!(f, "{}", value)
    }
}

impl Default for ContentPresenter {
    fn default() -> Self {
        Self {
            icon: "".to_string(),
            name: "".to_string(),
            id: 0,
            content_type: ContentType::ContentFolder,
            status: None,
            selected: None,
            presenter_id: "".to_string(),
        }
    }
}

impl ContentPresenter {
    fn id(content_type: ContentType, id: u64) -> String {
        format!("{}-{}", content_type, id)
    }
}

impl From<ContentFolder> for ContentPresenter {
    fn from(item: ContentFolder) -> Self {
        let content_type = ContentType::ContentFolder;

        ContentPresenter {
            name: item.name.to_string(),
            id: item.id,
            icon: content_type.icon().to_string(),
            presenter_id: ContentPresenter::id(content_type, item.id),
            content_type,
            ..Default::default()
        }
    }
}

impl From<TorrentContentFile> for ContentPresenter {
    fn from(item: TorrentContentFile) -> Self {
        let name = item.dest.unwrap_or(item.source).to_string();
        let content_type = ContentType::TorrentContentFile;

        ContentPresenter {
            name,
            id: item.id,
            icon: content_type.icon().to_string(),
            presenter_id: ContentPresenter::id(content_type, item.id),
            content_type,
            selected: Some(item.selected),
            ..Default::default()
        }
    }
}
