# muse-ci pr-2434 @ 2bcca0e15: PASS
2026-12-10 02:19Z, 6 min. Branch muse/pr-2434, base master~0.

- ok fetch (5s) 1 commit(s) on master~0, 3 files
- ok fmt (5s)
- ok metadata --locked (0s)
- ok qc scripts (28s)
- ok changelog (0s)
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    2bcca0e15: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (44s)
- ok doc (73s)
- ok crap (cc of new/grown fns) (24s)
- ok cargo test --workspace (174s) 6157 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: 2bcca0e pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
