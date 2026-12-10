# muse-ci pr-2434 @ a009c7e70: PASS
2026-12-10 02:57Z, 2 min. Branch muse/pr-2434, base master~0.

- ok fetch (3s) 2 commit(s) on master~0, 3 files
- ok fmt (4s)
- ok metadata --locked (0s)
- ok qc scripts (23s)
- ok changelog (0s)
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    a009c7e70: has a Claude co-author trailer; Muse commits credit Muse only
    2bcca0e15: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (11s)
- ok doc (4s)
- ok crap (cc of new/grown fns) (0s)
- ok cargo test --workspace (101s) 6157 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: 2bcca0e pass, a009c7e pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
