# Result RDA (Wave 12/13 Morning)

All paths below are under `🧰️framework/`; `OS` = `🛍️products/💻️os/🔨️modules/`.

## Done / Verified by

1. semio-framework-native-storage-verification: DONE.
   - Cause: test compared `Vec<&String>` keys with `Vec<&str>` literals.
   - Fix: `.keys().map(String::as_str)` in the key-order assertion.
   - File: `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/⏱️verification/🧪️tests/🦀️.rs`.
   - Verified: `test --no-run` rc 0, `test` 4 passed, 0 failed.
2. semio-os-flow-drawing: DONE.
   - Cause: test-only oracle `usvg` was not a dev-dependency of the crate.
   - Fix: `[dev-dependencies] usvg = "0.45.1"` (already in Cargo.lock, used by other crates, offline) plus the `"usvg 0.45.1"` entry in the semio-os-flow-drawing package of `Cargo.lock`. (An earlier Cargo.toml edit during the flight-69 freeze was reverted within seconds; re-applied after VIEW READY.)
   - Files: `OS🌊️flow/🖍️drawing/📦️packages/🦀️rust/Cargo.toml`, `Cargo.lock`.
   - Verified: `test` 46 passed, 0 failed (after FLIGHT 69 LANDED).
3. semio-os-flow-host: COMPILES, TESTS STILL RED (not done).
   - Cause 1 (fixed): example moved to `OS🌊️flow/🗿️artifacts/🌊️flow/📚️examples/🎬️demo/🖼️assets/🗣️.dsl.semio`; a peer repointed both `include_str!` in `🧪️tests/🔬️unit/🕸️node-graph-surface-and-dag-edges/🦀️.rs` at 06:48.
   - Cause 2 (fixed): fixture close loop in `🧪️tests/🔬️unit/🧰️fixture-session-operators-and-registry-host/🦀️.rs` used a fixed 64-byte grant and now trips RET's "same insufficient grant repeated" guard; now `self.retirement.exact_grant(64)`.
   - Remaining (product, not fixed): `FlowHost::add_widget`/`connect_ports` history encode fails with `HistoryRefused(NativeEncoding(UnsupportedOwner "original work requires its original caller loan"))` (value work-action `prepare`, `🔨️modules/🌱️value/🎟️control/🧬️contract/🎟️work-action/⚙️operation/🦀️.rs:155`): the synchronous host edit path installs no original caller loan. A failing test then aborts the whole test binary (fixture Drop panics "registry final-root payload is missing"), so every later test shows FAILED. Separately `a_coalesced_tick_parks_a_whole_wave_and_paints_every_member_computing` (🔁️extension-bridge-and-chain-census-laws:122) parks `[]` instead of `["left","right"]`. This needs the owner of the work-loan/retained-work migration; logs in scratchpad `host2.log`, `host3.log`.
4. semio-os-flow-vcs: DONE.
   - Cause: `ArtifactCanonicalJsonText` gained an `Octets` variant; two exhaustive matches.
   - Fix: `Native(_) | Octets(_)` arms (both sites).
   - File: `OS🌊️flow/🌿️vcs/🧪️tests/🔬️flow-canonical/🦀️.rs`.
   - Verified: `test` 5 passed, 0 failed.
5. semio-os-mcp-dispatch: DONE.
   - Cause: `GatewayError.details` is now a plain `serde_json::Value` (not Option); and the product (correctly) refuses gateway-owned capabilities in action_prepare, while the test helper `synthetic_capability` built gateway-owned ones.
   - Fix: `details["..."]` access; `synthetic_capability` is now plugin-owned; the direct-gateway-tool test sets `CapabilityOwner::Gateway` explicitly.
   - File: `OS🌉️mcp/🔀️dispatch/🧪️tests/🔬️quick/🦀️.rs`.
   - Verified: `test` 45 passed, 0 failed.

## Not done
- Crate 3 (semio-os-flow-host) test failures above.
