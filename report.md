# muse-ci pr-2433 @ b6cfed9c2: PASS
2026-12-10 02:12Z, 6 min. Branch muse/pr-2433, base master~0.

- ok fetch (18s) 1 commit(s) on master~0, 2 files
- ok fmt (6s)
- ok metadata --locked (1s)
- ok qc scripts (135s)
- ok changelog (0s)
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    b6cfed9c2: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (51s)
- ok doc (37s)
- ok crap (cc) (0s) no touched crate
- ok cargo test --workspace (159s) 6157 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: b6cfed9 pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
