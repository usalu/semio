# Rust compiler custody native fallback

## Problem

On macOS hosts without the case-sensitive compiler partition every `repo test-file` case with a Rust subject failed in "rust subject host preparation": `Compiler partition custody refused: Unavailable(Identity)`, exit 2. `with_compiler_custody` (session module of the cargo command) required `with_mounted_compiler_partition`, and the `None` branch of `Launch::begin` still passed `darwin = cfg!(target_os = "macos")` to `begin_at`, which gates on the dedicated partition.

## Design

The install path already had the policy in TypeScript (`native-fallback`). The Rust session now applies the same policy, sourced from the same schema (`Protocol.rust` section added to the native-fallback schema, read with `include_str!`; no constant is duplicated).

1. `with_compiler_custody` (darwin) tries the held mounted partition first. The body is kept in an `Option`, so it runs at most once.
2. On refusal, and only when the body has not run yet, cancellation has not been requested, and `native_fallback::applies(darwin, error.reason(), env)` holds, the bilingual notice is printed once (stderr) and the body runs with `CompilerCustody { native: true }`.
3. Otherwise the old behaviour stays: print the refusal, exit 130 on cancellation, 2 otherwise.
4. `Launch::begin` maps the custody to a store: held mount (darwin gate), native (plain store, `darwin = false`, on the plain machine-state partition `.cache/b/r` through `machine_state_placement`, ignoring `SEMIO_RUST_PARTITION_DIRECTORY`), plain (other platforms, `darwin = false`). `begin_at` now delegates to `begin_in`, which takes an explicit partition.

Deviation from the TS twin: the Rust session does not use `~/.cache/semio/native-fallback/...`. A first attempt with that directory started with an empty Cargo home and failed in the offline registry (`no matching package named serde`), because the offline registry is carried in `<store>/cargo/home` of the machine-state partition (`.cache/b/r/m` here, seeded by dependency sync). The native store is therefore exactly the store a Linux worker uses; it is machine-state placement (outside the worktree where machine state is declared, as on fleet workers) and reuses the carried registry.

### Decision (pure function over `GraphReservationError::reason()`)

Fallback only on darwin, with `SEMIO_REPO_NATIVE_FALLBACK` not `off`, and when the reason is one of:

| reason | meaning |
| --- | --- |
| `store-Unsupported` | case capability refusal (case-insensitive volume, no case-sensitive attachment) |
| `store-Unavailable:identity` | no store identity was ever provisioned (the observed failure) |
| `store-Unavailable:compiler-partition-receipt` | no compiler image receipt |
| `store-Unavailable:directory-attachment` | no attachment observable |
| `store-Unavailable:lease-namespace-directory` | no lease database (TS: "Existing lease database required") |
| `store-Unavailable:boot-ledger-absent` | no boot ledger (TS: "Existing Darwin compiler custody required") |
| `store-ImageMissing:*` | image of a partition missing |

Never a fallback (real faults or transient): `Cancelled`, `LeaseBusy`, `Changed`, `Invalid`, and the `Unavailable` checks `lease-transaction`, `host-boot`, `boot-not-committed`, `image-*`, `journal-absent`, `record-*`, `report-directory`, `serving-copy-*`, `snapshot-*`, `snapshots-directory`, `serving`.

### Other darwin assumptions in the session

- Ledger, profile guard, lanes, scheduler, unit cache, hooks (`ensure_registry`), and `bind_cargo_home` all work from `launch.store()`; they behave as on Linux with a plain store. `HeldCompilerStore` is only built for the held custody. Nothing else in the cargo command crate branches on darwin (the `platform` local in `place` is unused).
- `partition_of` (dedicated placement via `SEMIO_RUST_PARTITION_DIRECTORY`) is bypassed by the fallback on purpose; the fallback is by definition not the dedicated partition.
- Limitation: if the custody fails after the body ran (post-body recheck), the body is not repeated; that refusal stays exit 2 as before.

## Files changed

- `.../💻️client/🔌️mcp/🔨️build/📦️release/🛟️native-fallback/🧬️schema/🔣️.json`: new `Protocol.rust` section (notice en/de, absent reasons and prefixes).
- `.../📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🛟️native-fallback/🦀️.rs` (new): `applies`, `notice`, unit tests.
- `.../🛤️session/🛟️native-fallback/🧪️tests/🔣️.json` (new): decision rows (mirroring the TS decision rows: case refusal, absent custody, switched off, other switch value, other platform, real faults).
- `.../🛤️session/🦀️.rs`: `CompilerCustody.native`, `with_compiler_custody`, `Launch::begin`, `begin_at` / `begin_in`.

The third-party cross-check requirement is met by the existing TS twin: its decision rows and the Rust rows share the schema and the same `off` switch; no new external library was added.

## Test results

- `native_fallback` unit tests (decision rows, bilingual notice) pass; `cargo_request::session`: 33 passed.
- Release build of the CLI package with a private target dir succeeded (the shared worktree's `Cargo.lock` was out of date for `--locked` because of peers' concurrent edits, so the final build ran without `--locked`; `Cargo.lock` was rewritten by cargo).

## End-to-end: `repo test-file .../blockers/tests/ranking/*.feature`

Result: NOT passing yet, but the custody refusal is gone.

- Before: `rust subject host preparation exited 2`, `Compiler partition custody refused: Unavailable(Identity)`.
- After (new binary, local run): the bilingual native fallback notice is printed once, the Cargo session starts in lane `p5a006`/`pd0ebd` on the native store, then fails in the next step: the refresh of the hermetic host `Cargo.lock` runs offline and cannot select `serde ^1.0.228` because the only locked and carried version `serde 1.0.229` is yanked on crates.io (reproduced with a plain `cargo generate-lockfile` and `CARGO_NET_OFFLINE=true` over the carried Cargo home). This is independent of the custody and needs its own fix (the host lock should be seeded from the workspace `Cargo.lock`, which pins the yanked version).
- The Python oracle subject passes (`passed=2 failed=0 parity=1/1`).
- The harness dispatched a second run to worker g1-m07, which uses its installed (old) `repo`; it fails the same way until reinstalled.
