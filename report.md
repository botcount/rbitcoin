# muse-ci pr-2437 @ 6e7eb8f36: PASS
2026-12-10 02:43Z, 4 min. Branch muse/pr-2437, base master~0.

- ok fetch (5s) 1 commit(s) on master~0, 3 files
- ok fmt (5s)
- ok metadata --locked (0s)
- ok qc scripts (28s)
- ok changelog (0s)
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    6e7eb8f36: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (44s)
- ok doc (18s)
- ok crap (cc of new/grown fns) (1s)
- ok cargo test --workspace (181s) 6157 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: 6e7eb8f pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
