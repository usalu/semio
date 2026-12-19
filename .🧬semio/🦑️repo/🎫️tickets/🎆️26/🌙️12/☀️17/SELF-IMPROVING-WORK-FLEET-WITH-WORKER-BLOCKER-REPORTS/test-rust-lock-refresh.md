# Test-Rust Lock Refresh (g1-server-203)

## Reproduction
`SEMIO_LANGUAGE=en repo test-rust semio-framework-repo-blockers` fails after about 170 s with "The Cargo.lock of /Users/ueli/Documents/semio cannot be refreshed: crate serde_json cannot be resolved ... Cargo could not describe the workspace test targets."

## Cause
- Not a stale lock: the workspace `Cargo.lock` pins `serde_json 1.0.154`, and `repo cargo -- metadata --locked --no-deps` succeeds.
- Not a registry without the version: the carried registry (`.cache/b/r.carry/cargo/home`, 785 archives) holds `serde_json-1.0.154`.
- This host has no case-sensitive compiler partition, so Cargo runs on the plain store `.cache/b/r/m`. Its `cargo/home` holds only `registry/CACHEDIR.TAG`; the carry stash is restored only when the dedicated image opens, so it is never restored here (blocker g1-server-221).
- `test-rust` first runs the discovery child `repo cargo -- metadata`. Its mutable-lock hook (`lock::ensure`, native Rust) runs the locked probe and then the minimal offline `cargo metadata`. On the empty home Cargo answers `no matching package named serde_json found`, not `failed to download`.
- The TypeScript module fetched the registry only on the `failed to download ... --offline` marker. The native Rust module had no registry fetch in this path at all, and the fetch in the `test-rust` command runs after discovery. The lock was refused as "unresolvable".
- `test-file` is unaffected: its hermetic host lock is seeded from the workspace lock and goes through the same `ensure` function. There is one implementation per language (TypeScript `ensureCargoLockV1`, native `lock::ensure`), both driven by the same schema and fixtures, so no second seeding path needed unifying.

## Fix (schema-first, both languages)
- Schema `🦀️cargo-workspace/🔒️lock/🧬️schema/🔣️.json` (native copy `🛤️native/🔒️lock/🧬️schema/lock.json`, now identical in `Policy`): `offlineArchiveMarker` is now `coldRegistryMarker` and also matches ``no matching package named `X` found``.
- TypeScript `ensureCargoLockV1`: uses the new marker. A cold home triggers `ensureRegistry` (when the network grant allows it) and a retry of the minimal refresh. A truly unknown crate still refuses, because a registry without a gap fetches nothing.
- Native `lock/🦀️.rs`: new `cold_registry()` and a `Port::ensure_registry` hook (default `None`). `ProcessPort` gets `home` and fetches through `ensure_registry`. The mutable-lock hook passes the shared `registry_home()` helper (extracted from the registry hook). The same provisional-lock rule (`path_only`) guards the retry, and a fetch failure restores the lock.
- Fixtures and tests:
  - `🧷️locked-arguments/🧪️tests/cold-registry.json` gained `online-empty-index`, `offline-empty-index` and `online-unknown-crate`. The TS test checks them against a sqlite oracle and passes.
  - The native test `a_cold_registry_is_fetched_once_...` replays the same JSON, and `the_cold_registry_marker_equals_the_policy_regex_...` checks the markers against the `regex` crate. `semio-framework-repo-cargo-lock`: 19 passed.
  - The stale native assertion "every unlocked call carries `--locked`" now exempts the minimal refresh arguments, which the earlier host-lock change introduced.
  - `semio-framework-repo-cli` (hooks, `ProcessPort` callers) `cargo check` passes.

## Verification limits
- The installed `repo` is a native binary. `repo run repo-mcp:install` ran for about 16 min and failed with `Original source cut required (reference 286db379)`, so the fix is verified by unit and fixture tests only. `repo test-rust semio-framework-repo-blockers` still fails until a reinstall succeeds (g1-server-220).
- `repo cargo -- fetch --locked` failed with "Tool execution failed: never" (g1-server-222), so the interim workaround was not available.

## `semio-framework-repo-doctor` (fresh native storage changes)
`repo test-rust` cannot run it yet. With the native-fallback recipe (`cargo +nightly-2026-07-20 test -p semio-framework-repo-doctor --offline`, scratchpad target) the crate compiles with warnings only, and `10 passed; 0 failed`. The oracle test `zz_temporary_print_oracle_rows` looks like a leftover from a peer and should be removed or promoted.

## Blockers
- Resolved: g1-server-203, fixed in source and effective after the native reinstall.
- Reported: g1-server-220 (install fails with source cut), g1-server-221 (plain store never restores the carried Cargo home), g1-server-222 (`fetch` fails with "never").
