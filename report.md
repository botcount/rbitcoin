# muse-ci pr-2460 @ ebe73df50: PASS
2026-12-10 20:00Z, 4 min. Branch muse/pr-2460, base master~3.

- ok fetch (10s) 2 commit(s) on master~3, 7 files
- ok fmt (5s)
- ok metadata --locked (0s)
- ok qc scripts (25s)
- ok changelog (0s)
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    ebe73df50: has a Claude co-author trailer; Muse commits credit Muse only
    1af120e2b: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (38s)
- ok doc (18s)
- ok crap (cc of new/grown fns) (1s)
- ok cargo test --workspace (167s) 6185 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: ebe73df pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
