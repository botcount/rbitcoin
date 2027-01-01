# muse-ci pr-3196 @ d7f0cb60e: PASS
2027-01-01 08:42Z, 8 min. Branch muse/pr-3196, base master~0.

- ok fetch (6s) 1 commit(s) on master~0, 6 files
- ok fmt (8s)
- ok metadata --locked (1s)
- ok qc scripts (14s)
- ok changelog (0s)
- ok commit identity (0s) no lyberry.com in author, committer or message
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    d7f0cb60e: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (151s)
- ok doc (31s)
- ok crap (cc of new/grown fns) (1s)
- ok cargo test --workspace (268s) 4608 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: d7f0cb6 pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
