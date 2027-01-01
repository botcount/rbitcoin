# muse-ci pr-3198 @ aec4764e0: PASS
2027-01-01 15:54Z, 3 min. Branch muse/pr-3198, base master~0.

- ok fetch (3s) 1 commit(s) on master~0, 3 files
- ok fmt (5s)
- ok metadata --locked (0s)
- ok qc scripts (5s)
- ok changelog (0s)
- ok commit identity (0s) no lyberry.com in author, committer or message
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    aec4764e0: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (43s)
- ok doc (16s)
- ok crap (cc of new/grown fns) (0s)
- ok cargo test --workspace (158s) 4608 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: aec4764 pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
