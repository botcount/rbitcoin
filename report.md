# muse-ci pr-2410 @ 875b113e7: PASS
2026-12-09 15:30Z, 4 min. Branch muse/pr-2410, base master~0.

- ok fetch (2s) 1 commit(s) on master~0, 4 files
- ok fmt (5s)
- ok metadata --locked (0s)
- ok qc scripts (26s)
- ok changelog (0s)
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    875b113e7: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (39s)
- ok doc (16s)
- ok crap (cc of new/grown fns) (0s)
- ok cargo test --workspace (170s) 6092 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: 875b113 pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
