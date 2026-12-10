# muse-ci pr-2436 @ d568c3577: PASS
2026-12-10 02:37Z, 5 min. Branch muse/pr-2436, base master~0.

- ok fetch (8s) 1 commit(s) on master~0, 5 files
- ok fmt (6s)
- ok metadata --locked (0s)
- ok qc scripts (35s)
- ok changelog (0s)
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    d568c3577: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (50s)
- ok doc (19s)
- ok crap (cc of new/grown fns) (2s)
- ok cargo test --workspace (205s) 6158 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: d568c35 pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
