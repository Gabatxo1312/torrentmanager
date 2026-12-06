use serde::{Deserialize, Serialize};

use crate::database::operation::Operation;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum TorrentOperation {
    ImportTorrent {
        id: u64,
        name: String,
        folder: (u64, String),
    },
    ImportMagnet {
        id: u64,
        name: String,
        folder: (u64, String),
    },
    ResolveMagnet {
        id: u64,
        name: String,
    },
    MoveTorrent {
        id: u64,
        name: String,
        previous_folder: (u64, String),
        new_folder: (u64, String),
    },
}

impl From<TorrentOperation> for Operation {
    fn from(o: TorrentOperation) -> Self {
        Self::Torrent(o)
    }
}
