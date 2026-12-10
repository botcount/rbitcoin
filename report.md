# muse-ci pr-2459 @ 67091d469: PASS
2026-12-10 19:24Z, 4 min. Branch muse/pr-2459, base master~0.

- ok fetch (9s) 1 commit(s) on master~0, 10 files
- ok fmt (5s)
- ok metadata --locked (0s)
- ok qc scripts (24s)
- ok changelog (0s)
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    67091d469: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (30s)
- ok doc (14s)
- ok crap (cc of new/grown fns) (0s)
- ok cargo test --workspace (165s) 6184 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: 67091d4 pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
