use camino::Utf8PathBuf;
use hightorrent_api::hightorrent::{MagnetLink, TorrentFile, TorrentID};

use crate::database::content_folder::ContentFolder;

/// A category to store associated files.
///
/// Each category has a name and an associated path on disk, where
/// symlinks to the content will be created.

#[derive(Debug, Clone, toasty::Model)]
pub struct Torrent {
    #[key]
    #[auto]
    pub id: u64,
    pub torrent_id: String,
    #[unique]
    pub torrent_file: Option<Vec<u8>>,
    pub magnet_link: String,
    pub name: String,
    #[index]
    pub content_folder_id: u64,
    #[belongs_to]
    pub content_folder: toasty::Deferred<ContentFolder>,
    pub status: TorrentStatus,
}

impl Torrent {
    pub fn torrent_id(&self) -> TorrentID {
        TorrentID::new(&self.torrent_id).expect("invalid TorrentID")
    }

    pub fn magnet_link(&self) -> MagnetLink {
        MagnetLink::new(&self.torrent_id).expect("invalid TorrentID")
    }

    pub fn parsed_torrent_file(&self) -> Option<TorrentFile> {
        self.torrent_file
            .as_deref()
            .and_then(|b| TorrentFile::from_slice(b).ok())
    }
}

/// The status of a torrent during the import pipeline, from
/// first upload until files are imported.
#[derive(Clone, Debug, PartialEq, toasty::Embed)]
pub enum TorrentStatus {
    /// Magnet is resolving to a torrent
    Resolving,
    /// Torrent is downloading data
    Downloading,
    /// Torrent has finished downloading, awaiting validation to import files.
    Downloaded,
    /// Torrent import has been validated, symlinks are being created.
    Validated,
    /// Torrent is finished and imported.
    Imported,
}
