# muse-ci pr-2428 @ 648496c5a: PASS
2026-12-09 23:30Z, 3 min. Branch muse/pr-2428, base master~12.

- ok fetch (2s) 1 commit(s) on master~12, 4 files
- ok fmt (4s)
- ok metadata --locked (0s)
- ok qc scripts (23s)
- ok changelog (0s)
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    648496c5a: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (32s)
- ok doc (14s)
- ok crap (cc of new/grown fns) (1s)
- ok cargo test --workspace (155s) 6146 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: 648496c pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
