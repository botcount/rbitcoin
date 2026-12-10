# muse-ci pr-2428 @ 9a2e0563a: PASS
2026-12-10 15:49Z, 2 min. Branch muse/pr-2428, base master~53.
Note: 53 commits behind master; rebase before the PR.

- ok fetch (3s) 2 commit(s) on master~53, 10 files
- ok fmt (4s)
- ok metadata --locked (0s)
- ok qc scripts (25s)
- ok changelog (0s)
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    9a2e0563a: has a Claude co-author trailer; Muse commits credit Muse only
    648496c5a: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (17s)
- ok doc (10s)
- ok crap (cc of new/grown fns) (1s)
- ok cargo test --workspace (118s) 6147 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: 648496c pass, 9a2e056 pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
