# muse-ci pr-3199 @ f5d483322: PASS
2027-01-01 16:01Z, 3 min. Branch muse/pr-3199, base master~0.

- ok fetch (3s) 1 commit(s) on master~0, 4 files
- ok fmt (5s)
- ok metadata --locked (0s)
- ok qc scripts (5s)
- ok changelog (0s)
- ok commit identity (0s) no lyberry.com in author, committer or message
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    f5d483322: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (43s)
- ok doc (15s)
- ok crap (cc of new/grown fns) (0s)
- ok cargo test --workspace (150s) 4608 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: f5d4833 pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
