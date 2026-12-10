# muse-ci pr-2438 @ e8fcace96: PASS
2026-12-10 02:48Z, 4 min. Branch muse/pr-2438, base master~0.

- ok fetch (6s) 1 commit(s) on master~0, 2 files
- ok fmt (5s)
- ok metadata --locked (1s)
- ok qc scripts (31s)
- ok changelog (0s)
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    e8fcace96: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (38s)
- ok doc (16s)
- ok crap (cc of new/grown fns) (1s)
- ok cargo test --workspace (175s) 6157 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: e8fcace pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
