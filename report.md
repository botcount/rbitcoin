# muse-ci pr-2409 @ 8bc125882: PASS
2026-12-09 15:04Z, 4 min. Branch muse/pr-2409, base master~0.

- ok fetch (3s) 1 commit(s) on master~0, 3 files
- ok fmt (6s)
- ok metadata --locked (0s)
- ok qc scripts (25s)
- ok changelog (0s)
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    8bc125882: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (43s)
- ok doc (17s)
- ok crap (cc of new/grown fns) (0s)
- ok cargo test --workspace (161s) 6093 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: 8bc1258 pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
