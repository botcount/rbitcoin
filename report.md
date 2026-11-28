# muse-ci i2089 @ d9fe248d1: FAIL (cargo test --workspace)
2026-11-28 18:22Z, 2 min. Branch muse/i2089, base master~6.

- ok fetch (3s) 14 commit(s) on master~6, 20 files
- ok fmt (5s)
- ok metadata --locked (0s)
- ok qc scripts (19s)
- ok changelog (0s)
- ok clippy -D warnings (12s)
- ok doc (5s)
- ok crap (cc of new/grown fns) (0s)
- FAIL cargo test --workspace (104s)
    5512 passed, 3 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)
    FAILED archive::archive_phase_stats_cover_plan_and_commit_wall @ crates/rbitcoin-query/tests/archive.rs:252:9
      write sum 1814916 ≫ total 1584233

Rounds: 1d8a67a pass, c19fe8f pass, 29ca315 pass, 5dc6faa pass, 3d98bff pass, 35ecaee pass, d9fe248 fail
Full log: log.txt.gz on this branch (gzip, tail of each step).
