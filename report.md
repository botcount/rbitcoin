# muse-ci pr-2424 @ 91c34aa25: PASS
2026-12-09 21:45Z, 3 min. Branch muse/pr-2424, base master~4.

- ok fetch (3s) 1 commit(s) on master~4, 4 files
- ok fmt (5s)
- ok metadata --locked (0s)
- ok qc scripts (24s)
- ok changelog (0s)
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    91c34aa25: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (31s)
- ok doc (13s)
- ok crap (cc of new/grown fns) (0s)
- ok cargo test --workspace (152s) 6143 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: 91c34aa pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
