# muse-ci pr-3198 @ 326eae0b1: PASS
2027-01-02 19:39Z, 3 min. Branch muse/pr-3198, base master~2.

- ok fetch (6s) 2 commit(s) on master~2, 11 files
- ok fmt (6s)
- ok metadata --locked (0s)
- ok qc scripts (9s)
- ok changelog (0s)
- ok commit identity (0s) no lyberry.com in author, committer or message
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    326eae0b1: has a Claude co-author trailer; Muse commits credit Muse only
    aec4764e0: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (35s)
- ok doc (17s)
- ok crap (cc of new/grown fns) (1s)
- ok cargo test --workspace (163s) 4609 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: aec4764 pass, 326eae0 pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
