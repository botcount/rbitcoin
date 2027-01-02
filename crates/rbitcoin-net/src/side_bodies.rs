//! Side-block bodies from `submitblock`, kept across a restart in
//! `store/side_blocks/`, one file per hash. Core keeps every block it accepts
//! on disk. A body a peer sent stays in RAM only: the peer can send it again.

use bitcoin::consensus::{deserialize, serialize};
use bitcoin::{Block, BlockHash};
use std::path::{Path, PathBuf};
use std::str::FromStr;

const DIR: &str = "side_blocks";

fn dir(store: &Path) -> PathBuf {
    store.join(DIR)
}

/// Write `block` unless it has a file: a resubmit keeps its first-seen time.
/// Then drop the files of bodies no longer `held`, which keeps the directory
/// within [`crate::held_bodies::HeldBodies::CAP`] files. A failed write is
/// logged: the block is still held until the process exits.
pub(crate) fn save(store: &Path, block: &Block, held: impl Fn(&BlockHash) -> bool) {
    let dir = dir(store);
    let path = dir.join(block.block_hash().to_string());
    if !path.exists() {
        let written = std::fs::create_dir_all(&dir)
            .map_err(|e| e.to_string())
            .and_then(|()| {
                rbitcoin_store::file::write_synced_tmp_rename(&path, &serialize(block))
                    .map_err(|e| e.to_string())
            });
        if let Err(e) = written {
            rbitcoin_log::warn!("side block not kept across restart: {e}");
        }
    }
    sweep(store, held);
}

/// Every readable kept body, oldest first, so first-seen order survives.
pub(crate) fn load(store: &Path) -> Vec<Block> {
    let Ok(entries) = std::fs::read_dir(dir(store)) else {
        return Vec::new();
    };
    let mut found: Vec<_> = entries
        .flatten()
        .filter_map(|entry| {
            let written = entry.metadata().and_then(|m| m.modified()).ok()?;
            let block: Block = deserialize(&std::fs::read(entry.path()).ok()?).ok()?;
            Some((written, block))
        })
        .collect();
    found.sort_by_key(|(written, _)| *written);
    found.into_iter().map(|(_, block)| block).collect()
}

/// Remove every file that does not name a `held` body.
pub(crate) fn sweep(store: &Path, held: impl Fn(&BlockHash) -> bool) {
    let Ok(entries) = std::fs::read_dir(dir(store)) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let keep = name
            .to_str()
            .and_then(|n| BlockHash::from_str(n).ok())
            .is_some_and(|hash| held(&hash));
        if !keep {
            if let Err(e) = std::fs::remove_file(entry.path()) {
                rbitcoin_log::warn!("side block file not removed: {e}");
            }
        }
    }
}
