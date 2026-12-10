# muse-ci pr-2427 @ 1c92526dd: FAIL (cargo test --workspace)
2026-12-10 15:03Z, 3 min. Branch muse/pr-2427, base master~53.
Note: 53 commits behind master; rebase before the PR.

- ok fetch (5s) 3 commit(s) on master~53, 4 files
- ok fmt (5s)
- ok metadata --locked (0s)
- ok qc scripts (24s)
- ok changelog (0s)
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    1c92526dd: has a Claude co-author trailer; Muse commits credit Muse only
    45976223c: has a Claude co-author trailer; Muse commits credit Muse only
    4aa5b8d47: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (3s)
- ok doc (1s)
- ok crap (cc of new/grown fns) (0s)
- FAIL cargo test --workspace (170s)
    6145 passed, 4 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)
    FAILED ephemeral::isolated_broadcast_needs_getdata_and_pong @ crates/rbitcoin-net/tests/ephemeral.rs:1068:9
      assertion `left == right` failed /   left: ["version"] /  right: ["version", "verack", "inv"]
    FAILED run::empty_book_waits_for_a_discovered_target @ crates/rbitcoin-node/tests/run.rs:1042:5
      join took 174.244251ms

Rounds: 4aa5b8d pass, 4597622 pass, 1c92526 fail
Full log: log.txt.gz on this branch (gzip, tail of each step).
