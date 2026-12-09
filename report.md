# muse-ci pr-2427 @ 4aa5b8d47: PASS
2026-12-09 23:22Z, 4 min. Branch muse/pr-2427, base master~8.

- ok fetch (3s) 1 commit(s) on master~8, 4 files
- ok fmt (4s)
- ok metadata --locked (0s)
- ok qc scripts (23s)
- ok changelog (0s)
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    4aa5b8d47: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (30s)
- ok doc (13s)
- ok crap (cc of new/grown fns) (0s)
- ok cargo test --workspace (161s) 6147 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: 4aa5b8d pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
