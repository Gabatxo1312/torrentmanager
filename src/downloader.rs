use camino::Utf8PathBuf;
use hightorrent_api::Api;
use snafu::prelude::*;

use crate::{
    database::{
        operator::DatabaseOperator,
        torrent::{Torrent, TorrentStatus},
    },
    state::AppState,
};

#[derive(Debug, Snafu)]
pub enum DownloaderError {
    #[snafu(display("Failed to download the torrent in the Bittorrent backend"))]
    Backend { source: hightorrent_api::ApiError },
    #[snafu(display("The magnet `{name}` hasn't been resolved yet"))]
    NotResolved { name: String },
    #[snafu(display("Failed to save torrent state to DB"))]
    State { source: toasty::Error },
}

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
    pub async fn download(&mut self) -> Result<(), DownloaderError> {
        let torrent_file = self
            .torrent
            .parsed_torrent_file()
            .context(NotResolvedSnafu {
                name: self.torrent.name.clone(),
            })?;

        // Save downloading status in DB so if QBT fails to add the torrent,
        // we can notice that later and act manually or automatically.
        toasty::update!(self.torrent { status: TorrentStatus::Downloading })
            .exec(&mut self.db.state.database.clone())
            .await
            .context(StateSnafu)?;

        self.state
            .torrent_client
            .add()
            .save_path(self.torrent_path().as_str())
            .torrent(torrent_file)
            .send()
            .await
            .context(BackendSnafu)?;

        Ok(())
    }

    /// Create Torrent path from config and infohash
    fn torrent_path(&self) -> Utf8PathBuf {
        self.state
            .config
            .torrent_download_dir
            .join(self.torrent.torrent_id().as_str())
    }
}
