# muse-ci pr-2465 @ a78e9b8de: PASS
2026-12-10 20:42Z, 3 min. Branch muse/pr-2465, base master~6.

- ok fetch (2s) 1 commit(s) on master~6, 6 files
- ok fmt (4s)
- ok metadata --locked (0s)
- ok qc scripts (24s)
- ok changelog (0s)
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    a78e9b8de: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (30s)
- ok doc (14s)
- ok crap (cc of new/grown fns) (0s)
- ok cargo test --workspace (151s) 6184 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: a78e9b8 pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
