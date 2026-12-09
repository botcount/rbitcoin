Fixed

- **A txid `inv` no longer reads the store on a Tokio worker.** For a peer
  without `wtxidrelay`, the check whether an announced txid is already
  confirmed read the transaction table on the peer session task. Those reads
  now run as one job per `inv` on the blocking pool, as block `inv` lookups
  do. Announcement order, dedupe, relay and punishments are unchanged.
