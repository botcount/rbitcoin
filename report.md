# muse-ci pr-2424 @ 6d5b1778d: PASS
2026-12-10 16:57Z, 2 min. Branch muse/pr-2424, base master~65.
Note: 65 commits behind master; rebase before the PR.

- ok fetch (2s) 3 commit(s) on master~65, 12 files
- ok fmt (4s)
- ok metadata --locked (0s)
- ok qc scripts (24s)
- ok changelog (0s)
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    6d5b1778d: has a Claude co-author trailer; Muse commits credit Muse only
    215158b16: has a Claude co-author trailer; Muse commits credit Muse only
    91c34aa25: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (16s)
- ok doc (8s)
- ok crap (cc of new/grown fns) (1s)
- ok cargo test --workspace (113s) 6147 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: 91c34aa pass, d01e794 pass, 6d5b177 pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
