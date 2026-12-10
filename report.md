# muse-ci pr-2427 @ 45976223c: PASS
2026-12-10 01:04Z, 2 min. Branch muse/pr-2427, base master~12.

- ok fetch (3s) 2 commit(s) on master~12, 4 files
- ok fmt (4s)
- ok metadata --locked (0s)
- ok qc scripts (24s)
- ok changelog (0s)
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    45976223c: has a Claude co-author trailer; Muse commits credit Muse only
    4aa5b8d47: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (2s)
- ok doc (1s)
- ok crap (cc of new/grown fns) (0s)
- ok cargo test --workspace (86s) 6147 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: 4aa5b8d pass, 4597622 pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
