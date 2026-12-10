# muse-ci pr-2459 @ 6d2437c9d: PASS
2026-12-10 19:49Z, 4 min. Branch muse/pr-2459, base master~3.

- ok fetch (25s) 2 commit(s) on master~3, 10 files
- ok fmt (5s)
- ok metadata --locked (0s)
- ok qc scripts (26s)
- ok changelog (0s)
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    6d2437c9d: has a Claude co-author trailer; Muse commits credit Muse only
    67091d469: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (22s)
- ok doc (13s)
- ok crap (cc of new/grown fns) (1s)
- ok cargo test --workspace (148s) 6184 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: 67091d4 pass, 6d2437c pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
