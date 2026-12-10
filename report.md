# muse-ci pr-2460 @ c751b511f: PASS
2026-12-10 20:57Z, 1 min. Branch muse/pr-2460, base master~6.

- ok fetch (2s) 3 commit(s) on master~6, 9 files
- ok fmt (5s)
- ok metadata --locked (0s)
- ok qc scripts (24s)
- ok changelog (0s)
- warn commit trailer (0s) PR open: do not rewrite pushed commits; new commits need the trailer
    c751b511f: has a Claude co-author trailer; Muse commits credit Muse only
    ebe73df50: has a Claude co-author trailer; Muse commits credit Muse only
    1af120e2b: has a Claude co-author trailer; Muse commits credit Muse only
- ok clippy -D warnings (0s)
- ok doc (0s)
- ok crap (cc of new/grown fns) (0s)
- ok cargo test --workspace (86s) 6186 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: ebe73df pass, ca234c9 pass, c751b51 pass
Full log: log.txt.gz on this branch (gzip, tail of each step).
