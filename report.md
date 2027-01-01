# muse-ci pr-3202 @ 87b43d524: PASS
2027-01-01 16:19Z, 3 min. Branch muse/pr-3202, base master~0.

- ok fetch (3s) 1 commit(s) on master~0, 3 files
- ok fmt (5s)
- ok metadata --locked (0s)
- ok qc scripts (5s)
- warn changelog (0s)
    no changelog.d/*.md entry (CONTRIBUTING: one file per pull)
- ok commit identity (0s) no lyberry.com in author, committer or message
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    87b43d524: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (42s)
- ok doc (15s)
- ok crap (cc) (0s) no touched crate
- ok cargo test --workspace (154s) 4608 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: 87b43d5 pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
