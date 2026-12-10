# muse-ci pr-2462 @ 9fb143b16: PASS
2026-12-10 20:47Z, 1 min. Branch muse/pr-2462, base master~6.

- ok fetch (3s) 3 commit(s) on master~6, 17 files
- ok fmt (4s)
- ok metadata --locked (0s)
- ok qc scripts (24s)
- ok changelog (0s)
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    9fb143b16: has a Claude co-author trailer; Muse commits credit Muse only
    928906027: has a Claude co-author trailer; Muse commits credit Muse only
    369f62790: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (0s)
- ok doc (0s)
- ok crap (cc of new/grown fns) (0s)
- ok cargo test --workspace (84s) 6185 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: d9b4690 pass, 9fb143b pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
