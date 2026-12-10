# muse-ci pr-2428 @ 1c39442cf: PASS
2026-12-10 17:59Z, 3 min. Branch muse/pr-2428, base master~0.

- ok fetch (3s) 3 commit(s) on master~0, 10 files
- ok fmt (5s)
- ok metadata --locked (0s)
- ok qc scripts (25s)
- ok changelog (0s)
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    1c39442cf: has a Claude co-author trailer; Muse commits credit Muse only
    0583411d3: has a Claude co-author trailer; Muse commits credit Muse only
    8a8119589: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (23s)
- ok doc (14s)
- ok crap (cc of new/grown fns) (1s)
- ok cargo test --workspace (127s) 6179 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: 648496c pass, 9a2e056 pass, 1c39442 pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
