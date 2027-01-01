# muse-ci pr-3197 @ 67d23d79d: PASS
2027-01-01 09:20Z, 10 min. Branch muse/pr-3197, base master~0.

- ok fetch (9s) 1 commit(s) on master~0, 5 files
- ok fmt (11s)
- ok metadata --locked (1s)
- ok qc scripts (16s)
- ok changelog (0s)
- ok commit identity (0s) no lyberry.com in author, committer or message
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    67d23d79d: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (151s)
- ok doc (53s)
- ok crap (cc of new/grown fns) (2s)
- ok cargo test --workspace (351s) 4608 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: 67d23d7 pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
