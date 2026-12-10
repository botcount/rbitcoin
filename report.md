# muse-ci pr-2462 @ d9b4690f1: PASS
2026-12-10 20:34Z, 3 min. Branch muse/pr-2462, base master~6.

- ok fetch (4s) 2 commit(s) on master~6, 17 files
- ok fmt (4s)
- ok metadata --locked (0s)
- ok qc scripts (24s)
- ok changelog (0s)
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    d9b4690f1: has a Claude co-author trailer; Muse commits credit Muse only
    369f62790: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (32s)
- ok doc (13s)
- ok crap (cc of new/grown fns) (0s)
- ok cargo test --workspace (152s) 6185 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: d9b4690 pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
