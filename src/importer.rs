use camino::{Utf8Path, Utf8PathBuf};
use hightorrent_api::{Api, QBittorrentClient, hightorrent::SingleTarget};
use std::os::unix::fs::symlink;
use std::{fs, io};

use crate::{
    database::{
        operator::DatabaseOperator,
        torrent::{Torrent, TorrentError, TorrentStatus},
    },
    state::error::{ClientSnafu, LoggerSnafu},
};

use snafu::prelude::*;

pub struct Importer {
    operator: DatabaseOperator,
    client: QBittorrentClient,
}

impl Importer {
    pub fn new(client: QBittorrentClient, operator: DatabaseOperator) -> Self {
        Self { client, operator }
    }

    pub async fn list_downloading_torrent(&self) -> Result<(), TorrentError> {
        let downloading_torrent = self
            .operator
            .torrent()
            .filter_by_status(TorrentStatus::Downloading)
            .await?;

        for t in downloading_torrent {
            let target = SingleTarget::new(&t.torrent_id).unwrap();

            // See if Qbittorrent is 100%
            if let Ok(qb_torrent) = self.client.get(&target).await.context(ClientSnafu) {
                match qb_torrent {
                    Some(torrent) => {
                        if torrent.progress == 100 {
                            self.operator
                                .torrent()
                                .update_status(t, TorrentStatus::Downloaded)
                                .await?;

                            // self.symlink_flatten(
                            //     Utf8Path::new(torrent.path),
                            //     Utf8Path::new(t.path),
                            //
                            // );
                        }
                    }
                    None => log::error!("There are a difference between DB and Qbittorrent"),
                }
            }
        }

        Ok(())
    }

    fn symlink_flatten(&self, src: &Utf8Path, dst: &Utf8Path) -> io::Result<()> {
        for entry in src.read_dir_utf8()? {
            let entry = entry?;
            let file_type = entry.file_type()?;
            let src_path = entry.path();

            if file_type.is_dir() {
                self.symlink_flatten(src_path, dst)?;
            } else {
                let dst_path: Utf8PathBuf = dst.join(entry.file_name());
                let abs_src = src_path.canonicalize_utf8()?;
                symlink(abs_src, dst_path)?;
            }
        }
        Ok(())
    }
}
