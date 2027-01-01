# muse-ci pr-3201 @ ec2ba037d: PASS
2027-01-01 16:14Z, 3 min. Branch muse/pr-3201, base master~0.

- ok fetch (3s) 2 commit(s) on master~0, 4 files
- ok fmt (5s)
- ok metadata --locked (0s)
- ok qc scripts (5s)
- ok changelog (0s)
- ok commit identity (0s) no lyberry.com in author, committer or message
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    ec2ba037d: has a Claude co-author trailer; Muse commits credit Muse only
    b88512e21: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (42s)
- ok doc (15s)
- ok crap (cc of new/grown fns) (1s)
- ok cargo test --workspace (151s) 4608 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: ec2ba03 pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
