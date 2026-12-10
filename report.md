# muse-ci pr-2424 @ d01e794d3: PASS
2026-12-10 15:43Z, 2 min. Branch muse/pr-2424, base master~61.
Note: 61 commits behind master; rebase before the PR.

- ok fetch (2s) 2 commit(s) on master~61, 10 files
- ok fmt (4s)
- ok metadata --locked (0s)
- ok qc scripts (24s)
- ok changelog (0s)
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    d01e794d3: has a Claude co-author trailer; Muse commits credit Muse only
    91c34aa25: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (16s)
- ok doc (8s)
- ok crap (cc of new/grown fns) (1s)
- ok cargo test --workspace (114s) 6145 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: 91c34aa pass, d01e794 pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
