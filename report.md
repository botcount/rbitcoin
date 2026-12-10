# muse-ci pr-2463 @ 8425566b1: PASS
2026-12-10 20:38Z, 3 min. Branch muse/pr-2463, base master~0.

- ok fetch (3s) 2 commit(s) on master~0, 9 files
- ok fmt (4s)
- ok metadata --locked (0s)
- ok qc scripts (24s)
- ok changelog (0s)
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    8425566b1: has a Claude co-author trailer; Muse commits credit Muse only
    26231d4e8: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (28s)
- ok doc (13s)
- ok crap (cc of new/grown fns) (0s)
- ok cargo test --workspace (151s) 6190 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: 8425566 pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
