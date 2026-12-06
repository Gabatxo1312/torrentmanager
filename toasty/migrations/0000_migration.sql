CREATE TABLE "content_folders" (
    "id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
    "parent_id" INTEGER,
    "name" JSON NOT NULL
);
-- #[toasty::breakpoint]
CREATE INDEX "index_content_folders_by_parent_id" ON "content_folders" ("parent_id");
-- #[toasty::breakpoint]
CREATE TABLE "torrents" (
    "id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
    "torrent_id" TEXT NOT NULL,
    "torrent_file" BLOB,
    "magnet_link" TEXT NOT NULL,
    "name" TEXT NOT NULL,
    "content_folder_id" INTEGER NOT NULL,
    "status" TEXT NOT NULL CHECK ("status" IN ('resolving', 'downloading', 'downloaded', 'validated', 'imported'))
);
-- #[toasty::breakpoint]
CREATE UNIQUE INDEX "index_torrents_by_torrent_file" ON "torrents" ("torrent_file");
-- #[toasty::breakpoint]
CREATE INDEX "index_torrents_by_content_folder_id" ON "torrents" ("content_folder_id");
