use camino::Utf8PathBuf;
use hightorrent_api::{Api, ApiError, hightorrent::TorrentFile};
use snafu::prelude::*;

use crate::{
    database::{
        operator::DatabaseOperator,
        torrent::{Torrent, TorrentStatus},
    },
    state::{
        AppState,
        error::{AppStateError, NotResolvedSnafu, TursoSnafu},
    },
};

pub struct Downloader<'a> {
    state: AppState,
    torrent: &'a mut Torrent,
    db: DatabaseOperator,
}

impl<'a> Downloader<'a> {
    pub fn new(state: AppState, torrent: &'a mut Torrent, db: DatabaseOperator) -> Self {
        Self { torrent, state, db }
    }

    /// Get torrent file from torrent_file in Torrent
    pub async fn download(&mut self) -> Result<(), ApiError> {
        if let Ok(torrent_file) = self.torrent_file() {
            self.state
                .torrent_client
                .add()
                .save_path(self.torrent_path().as_str())
                .torrent(torrent_file)
                .send()
                .await?;
        }

        // passer le status du torent a downloading
        let _ = toasty::update!(self.torrent { status: TorrentStatus::Downloading })
            .exec(&mut self.db.state.database.clone())
            .await
            .context(TursoSnafu);

        Ok(())
    }

    /// Get torrent file from torrent_file in Torrent
    fn torrent_file(&self) -> Result<TorrentFile, AppStateError> {
        Ok(
            TorrentFile::from_slice(&self.torrent.torrent_file.as_ref().context(
                NotResolvedSnafu {
                    name: self.torrent.name.clone(),
                },
            )?)
            .unwrap(),
        )
    }

    /// Create Torrent path from config and infohash
    fn torrent_path(&self) -> Utf8PathBuf {
        let mut path: Utf8PathBuf = self.state.config.torrent_download_dir.clone();

        path.push(self.torrent.torrent_id().as_str());

        return path;
    }
}
