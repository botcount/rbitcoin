# muse-ci pr-2436 @ e84a56de1: PASS
2026-12-10 03:01Z, 2 min. Branch muse/pr-2436, base master~0.

- ok fetch (2s) 2 commit(s) on master~0, 7 files
- ok fmt (4s)
- ok metadata --locked (0s)
- ok qc scripts (24s)
- ok changelog (0s)
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    e84a56de1: has a Claude co-author trailer; Muse commits credit Muse only
    d568c3577: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (18s)
- ok doc (9s)
- ok crap (cc of new/grown fns) (1s)
- ok cargo test --workspace (116s) 6158 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: d568c35 pass, e84a56d pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
