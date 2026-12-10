# muse-ci pr-2433 @ 0f484da70: PASS
2026-12-10 15:23Z, 2 min. Branch muse/pr-2433, base master~41.

- ok fetch (8s) 3 commit(s) on master~41, 2 files
- ok fmt (5s)
- ok metadata --locked (0s)
- ok qc scripts (24s)
- ok changelog (0s)
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    0f484da70: has a Claude co-author trailer; Muse commits credit Muse only
    561e5e342: has a Claude co-author trailer; Muse commits credit Muse only
    b6cfed9c2: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (7s)
- ok doc (2s)
- ok crap (cc) (0s) no touched crate
- ok cargo test --workspace (99s) 6157 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: b6cfed9 pass, 0f484da pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
