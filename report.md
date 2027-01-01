# muse-ci pr-3200 @ b026a122e: PASS
2027-01-01 16:09Z, 4 min. Branch muse/pr-3200, base master~0.

- ok fetch (4s) 3 commit(s) on master~0, 5 files
- ok fmt (7s)
- ok metadata --locked (0s)
- ok qc scripts (7s)
- ok changelog (0s)
- ok commit identity (0s) no lyberry.com in author, committer or message
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    b026a122e: has a Claude co-author trailer; Muse commits credit Muse only
    c414fe4d7: has a Claude co-author trailer; Muse commits credit Muse only
    5fbc582ec: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (57s)
- ok doc (29s)
- ok crap (cc of new/grown fns) (1s)
- ok cargo test --workspace (163s) 4608 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: b026a12 pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
