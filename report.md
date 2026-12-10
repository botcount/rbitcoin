# muse-ci pr-2434 @ 08ea00d01: PASS
2026-12-10 17:44Z, 3 min. Branch muse/pr-2434, base master~53.
Note: 53 commits behind master; rebase before the PR.

- ok fetch (6s) 4 commit(s) on master~53, 3 files
- ok fmt (6s)
- ok metadata --locked (0s)
- ok qc scripts (24s)
- ok changelog (0s)
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    08ea00d01: has a Claude co-author trailer; Muse commits credit Muse only
    78224a7f9: has a Claude co-author trailer; Muse commits credit Muse only
    a009c7e70: has a Claude co-author trailer; Muse commits credit Muse only
    2bcca0e15: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (18s)
- ok doc (38s)
- ok crap (cc of new/grown fns) (1s)
- ok cargo test --workspace (114s) 6157 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: 2bcca0e pass, a009c7e pass, 78224a7 pass, 08ea00d pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
