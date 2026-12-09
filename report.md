# muse-ci pr-2412 @ 8dd4efc21: PASS
2026-12-09 18:53Z, 3 min. Branch muse/pr-2412, base master~0.

- ok fetch (3s) 1 commit(s) on master~0, 3 files
- ok fmt (4s)
- ok metadata --locked (0s)
- ok qc scripts (23s)
- ok changelog (0s)
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    8dd4efc21: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (21s)
- ok doc (13s)
- ok crap (cc of new/grown fns) (0s)
- ok cargo test --workspace (120s) 6127 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: ac85650 pass, 8dd4efc pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
