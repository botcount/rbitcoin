# muse-ci pr-2463 @ 2f116459b: PASS
2026-12-15 02:04Z, 4 min. Branch muse/pr-2463, base master~0.

- ok fetch (6s) 3 commit(s) on master~0, 9 files
- ok fmt (5s)
- ok metadata --locked (0s)
- ok qc scripts (26s)
- ok changelog (0s)
- ok commit identity (0s) no lyberry.com in author, committer or message
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    2f116459b: has a Claude co-author trailer; Muse commits credit Muse only
    297b22796: has a Claude co-author trailer; Muse commits credit Muse only
    ccacd0062: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (23s)
- ok doc (24s)
- ok crap (cc of new/grown fns) (1s)
- ok cargo test --workspace (163s) 6294 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: 8425566 pass, 9d5db6b pass, 2f11645 pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
