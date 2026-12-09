# muse-ci rpc-tx-version-unsigned @ 77d8fb08c: FAIL (qc scripts)
2026-12-09 01:54Z, 4 min. Branch muse/rpc-tx-version-unsigned, base master~3.

- ok fetch (5s) 1 commit(s) on master~3, 7 files
- ok fmt (5s)
- ok metadata --locked (0s)
- FAIL qc scripts (25s)
    [cargo deny] warning[license-not-encountered]: license was not encountered | /var/cache/private/muse-build/src/rpc-tx-version-unsigned/deny.toml:28:6 | warning[license-not-encountered]: license was not encountered | /var/cache/private/muse-build/src/rpc-tx-version-unsigned/deny.toml:20:6 | warning[license-not-encountered]: license was not encountered | /var/cache/private/muse-build/src/rpc-tx-version-unsigned/deny.toml:27:6
- ok changelog (0s)
- ok commit trailer (0s) 1 commit(s) credit Muse
- ok clippy -D warnings (36s)
- ok doc (14s)
- ok crap (cc of new/grown fns) (0s)
- ok cargo test --workspace (159s) 6092 passed, 2 failed, 5 ignored (1 need sudo/root, cannot run in the sandbox: outbound_full_relay_refills_to_max_outbound; upstream CI runs them)

Rounds: 77d8fb0 fail
Full log: log.txt.gz on this branch (gzip, tail of each step).
