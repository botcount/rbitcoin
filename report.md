# muse-ci pr-2435 @ 0685c9444: PASS
2026-12-10 02:32Z, 6 min. Branch muse/pr-2435, base master~0.

- ok fetch (24s) 1 commit(s) on master~0, 3 files
- ok fmt (5s)
- ok metadata --locked (10s)
- ok qc scripts (59s)
- ok changelog (0s)
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    0685c9444: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (39s)
- ok doc (18s)
- ok crap (cc of new/grown fns) (1s)
- ok cargo test --workspace (213s) 6157 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: 0685c94 pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
