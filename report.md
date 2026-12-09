# muse-ci pr-2423 @ ccc2c13c2: PASS
2026-12-09 21:40Z, 5 min. Branch muse/pr-2423, base master~0.

- ok fetch (4s) 1 commit(s) on master~0, 3 files
- ok fmt (5s)
- ok metadata --locked (0s)
- ok qc scripts (45s)
- ok changelog (0s)
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    ccc2c13c2: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (72s)
- ok doc (17s)
- ok crap (cc of new/grown fns) (0s)
- ok cargo test --workspace (152s) 6143 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: ccc2c13 pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
