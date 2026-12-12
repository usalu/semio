# Lane LCK result (wave 12/11)

## Root cause (found, not a lock-refresh or registry bug)
- The lock refresh (`🛤️native/🔒️lock/🦀️.rs`: `cargo update --workspace --locked --offline` probe, then `update --workspace --offline`, online only for a missing crate) works. Proof: the same refresh added dev-dependency edges for kernel-db members to `Cargo.lock` during this lane (9 inserted lines in `git diff Cargo.lock`).
- `kurbo 0.13.1` and `image 0.25.10` are already in `Cargo.lock` (registry admission is fine; no network grant needed).
- Cargo never resolves dev-dependencies of non-member path dependencies. Root `Cargo.toml` has `exclude = ["🧰️framework", ...]` (since 251fa724c4a, 2026-10-08) and lists only product crates as `members`. Every crate under `🧰️framework/🔨️modules/**` (surface-paint, surface-tiled-map, pixels, companions, ...) is a non-member path dep. `cargo metadata --no-deps` reports 911 workspace members and neither paint nor tiled-map. So `check -p semio-framework-surface-paint --tests` can never see its `[dev-dependencies]` from the root workspace. The generated workspace manifest does not strip anything; there is nothing to fix in the refresh.
- Companion convention: framework modules test through their module owner script (`runNativeCargoTestsV1({manifestPath, packages})`, e.g. `🔲️pixels/📦️packages/🦀️rust/📜️script.ts`), which passes `--manifest-path`. `-p semio-framework-pixels-tests` from the root fails with "did not match any packages", confirming companions are outside the root workspace as well.
- paint's unit file `🧪️tests/🔬️unit/🦀️.rs` has used `image::`/`kurbo::` since Nov 22 (`01324745f80`); `kurbo` was added to `[dev-dependencies]` on Dec 9. Under the root workspace this `--tests` check has never been able to pass; only the lib check is meaningful there.

## Not done
- No source edit made. A fix means choosing the policy: (a) add paint and tiled-map to root `members` (reverses the framework exclude for them; grows the root lock and its lease), (b) give the surface module a runner script with `--manifest-path` like pixels, or (c) move the oracle tests into a companion crate with real `[dependencies]` on image/kurbo. I recommend (c)+(b), matching pixels; needs the dev-dependency owner's call.
- tiled-map: same class (non-member, no dev-dep edges in the lock); not separately compiled.

## Verified-by
- Lib check of paint passes (lane LIB); `--tests` re-run: same 21 unresolved `image`/`kurbo` errors, no lock/refresh message.
- `repo cargo -- check --manifest-path <paint Cargo.toml> --tests` was submitted (run `20261211T142821033Z-54481-72b8z7`) but still waited on machine capacity (more than 90 minutes) when I wrote this; result unknown.
