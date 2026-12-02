# Oversized Rust compile units: carving (2026-11-30)

Evidence: gis3d native component build refused; warden: units above the 1536 MB library ceiling (`semio-hub-gis` 4200, `semio-hub-stdio` 3101, `semio-s-artifact-gis-gismap-snapshot` 2480, `-xml-valid-apps` 2210, `-json-i-json-apps` 2160 MiB; `units.json` of run `whnlcNX`). Nothing was compiled in this change; every edit is made compile-correct by reading only.

## Cause (source, not data tables)

`semio-hub-gis` has 5 KB of root source, the two `*-apps` crates have 12 lines. The memory is monomorphisation of the app-generic instance runtime (`VcsArtifactApp<EditorApp<E>|ViewerApp<V>, Members>`), instantiated once per app and per crate that names it:
- the `dyn_enum_close!` dispatch (`PluginApp` has about 100 methods) instantiates the whole `PluginApp` impl per variant;
- `PluginBuilder::editor::<E>` / `viewer::<V>` instantiate `editor_registration`, `editor_instance` (`VcsArtifactApp::with_registry`) per app a second time in the plugin crate.

Prior art in the repo: the energy hub (`semio-hub-norm-energy`, 2069 to 795 MiB) via `PluginBuilder::registered::<AppCreate>` and per-app registration crates. This change applies that pattern to GIS and Stdio and extends the Stdio generator.

## 1. semio-hub-gis (4200 MiB)

Split: each of the 4 apps closes in its own crate, each app registration/instance runtime in its own registration crate. The hub lib keeps only the 4-variant enum over the 4 app enums, `.registered::<..>()` and the mutation rosters.
- New crates under `🌎️hub/🧩️compositions/🌍️gis/🗃️apps/`: `🗺️gismap/{✏️editor,👁️viewer}` (`semio-hub-gis-gismap-editor|viewer`), `🏔️gisterrain/{✏️editor,👁️viewer}` (`semio-hub-gis-gisterrain-editor|viewer`), each with `🪪️registration/` (`...-registration`). 8 crates.
- Edited: `🌎️hub/🧩️compositions/🌍️gis/🦀️.rs`, `🌎️hub/🧩️compositions/🌍️gis/📦️packages/🦀️rust/Cargo.toml`.
- Registered: `🌎️hub/Cargo.toml` (members, workspace dependencies), `🌎️hub/Cargo.lock`, `📋️build-owners.json`.
- Not moved (kept, consumers use `semio_hub_gis::inference` / `native_codecs`): `inference` (20 KB) and `native_codecs`. If the lib still peaks above about 1.3 GB after this, carve `inference` next (about a dozen consumers to repoint).
- Expected: lib near 0.8 to 1.2 GiB (energy analogue 795 MiB plus inference and codecs), apps near 1.0 to 1.7 GiB each (floor of one instantiation; energy apps measured 1.6 to 1.7 GiB and sit in the `norm-hub-apps` family budget, so the GIS apps may need a carving family entry if the measurement exceeds 1536).

## 2. semio-hub-stdio (3101 MiB) and the two apps crates

`semio-hub-stdio-json-i-json-apps` (2160) and `-xml-valid-apps` (2210) held 2 instantiations each (editor, viewer); the router held 18 registrations plus instance runtimes. All three are generated from `🧩️composition/🔣️.json` by `🧩️composition/🟦️.ts`, so the fix is schema-first:
- `🧩️composition/🔣️.json`: the 9 dialect libraries became 18 per-role libraries (`🗃️apps/<dialect>/{✏️editor,👁️viewer}`, enums `Stdio<Dialect>{Editor,Viewer}Apps`), one app each. All 9 dialects were split (txt too) for a uniform taxonomy.
- New per-role registration crates `🗃️apps/<dialect>/<role>/🪪️registration` (`semio-hub-stdio-<dialect>-<role>-registration`), 18; the old 9 dialect crates are removed (no shim).
- `🧩️composition/🟦️.ts`: new `snake`, `registeredSource`, `registrationLibrarySource`, `registrationPackages`; for the main (catalog) owner the router now emits `builder.registered::<..Create>(.._registration())` instead of `.editor::<>`/`.viewer::<>` and no longer emits the `impl From<VcsArtifactApp<..>>` conversions (the macro-generated `From<payload>` replaces them); `prepareStdioComposition` publishes each library's registration source and its `Composition Dependencies` region and adds the registration path dependencies to the router manifest. Non-main owners (pdf, cad, bim, ...) are unchanged.
- Router output written to match the generator exactly: `🔌️plugin/🦀️.rs`, `📦️packages/🦀️rust/Cargo.toml` region, the 18 library sources and 18 registration sources (bun is not on PATH here, so the generator was not run; the next `repo composition prepare` must be a no-op).
- Test updated for the new shape: `🧩️composition/🧪️tests/🧱️production-preparation/🟦️.ts` (library count equals variant count; registration crates, `registered` order equals contribution order, no `.editor::<`/`From<VcsArtifactApp<` in the router; scratch copy includes registration manifests).
- Registered: `🌎️hub/Cargo.toml` (36 members; the 9 old ones dropped), `🌎️hub/Cargo.lock`, `📋️build-owners.json`.
- Expected: per-role dispatch crates about 0.8 to 1.2 GiB (the two measured 2.1 GiB crates held two apps), registration crates about 1.0 to 1.2 GiB (energy analogue 1191 MiB), router about 0.8 GiB.

## 3. semio-s-artifact-gis-gismap-snapshot (2480 MiB)

1535 lines, but five `DslRecord` derives (`Child`, `Member`, `Value` with 9 fields, `Feature`, `Map`) plus `DslScalar` and the `Octets` field type, all expanding the controlled/borrowed/native codec code, sat in the same unit as the snapshot type, the Pack, SQLite and DSL text impls. Trait impls for `GisMapSnapshot` must stay with the type (orphan rule), so the snapshot-independent record layer was carved out:
- New crate `semio-s-artifact-gis-gismap-snapshot-records` at `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/📸️snapshot/📦️pack/🗃️records` (records `🦀️.rs` and `📦️packages/🦀️rust/Cargo.toml`): the five records, `Kind`, `Octets` with its `DslField` and `BorrowedDslField` impls; fields are `pub`.
- `…/📦️pack/🦀️.rs` (owned_pack): imports `Map`, `Octets` (re-exported) and the rest from the new crate; `Map::from_snapshot` became the free function `map_from_snapshot` (inherent impls on a foreign type are not allowed); callers in the pack impl and in `🚪️io/📝️text/📸️snapshot/🦀️.rs` updated. All downstream paths (`owned_pack`, `schema`, `binary`) are unchanged.
- Registered: gismap workspace `Cargo.toml` (member), snapshot crate manifest (dependency), lock files `gismap`, `gisterrain`, `🏭️bridge`, `🧑‍💻dev/🧹️fixture-sweep`, `🧑‍💻dev/🎭️variants/🌍️gis/💡️services`, `🌎️hub`, `📋️build-owners.json`.
- Confidence is lower than for 1 and 2: no per-item profile exists, so the saving is estimated (derive output is the dominant per-struct cost). If the snapshot unit still exceeds the ceiling, the next cut is to move the SQLite `📏️cells` admission and the text codec bodies behind record-level functions (they only need `Map`), keeping thin trait impls in the snapshot crate.

## Verification (one cargo lane; run in this order, wasm target as in the failing run)

Replace `<abs>` with the absolute manifest path.
```
repo cargo --lang=en --store=shared --configuration=prototype -- check -j 2 --manifest-path /Users/ueli/Documents/semio/🌎️hub/Cargo.toml -p semio-hub-gis-gismap-editor -p semio-hub-gis-gismap-viewer -p semio-hub-gis-gisterrain-editor -p semio-hub-gis-gisterrain-viewer
repo cargo --lang=en --store=shared --configuration=prototype -- check -j 2 --manifest-path /Users/ueli/Documents/semio/🌎️hub/Cargo.toml -p semio-hub-gis-gismap-editor-registration -p semio-hub-gis-gismap-viewer-registration -p semio-hub-gis-gisterrain-editor-registration -p semio-hub-gis-gisterrain-viewer-registration
repo cargo --lang=en --store=shared --configuration=prototype -- check -j 2 --manifest-path /Users/ueli/Documents/semio/🌎️hub/Cargo.toml -p semio-hub-gis
repo cargo --lang=en --store=shared --configuration=prototype -- check -j 2 --manifest-path /Users/ueli/Documents/semio/✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/Cargo.toml -p semio-s-artifact-gis-gismap-snapshot-records
repo cargo --lang=en --store=shared --configuration=prototype -- check -j 2 --manifest-path /Users/ueli/Documents/semio/✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/Cargo.toml -p semio-s-artifact-gis-gismap-snapshot
repo cargo --lang=en --store=shared --configuration=prototype -- check -j 2 --manifest-path /Users/ueli/Documents/semio/🌎️hub/Cargo.toml -p semio-hub-stdio-xml-valid-editor-apps -p semio-hub-stdio-xml-valid-viewer-apps -p semio-hub-stdio-json-i-json-editor-apps -p semio-hub-stdio-json-i-json-viewer-apps
repo cargo --lang=en --store=shared --configuration=prototype -- check -j 2 --manifest-path /Users/ueli/Documents/semio/🌎️hub/Cargo.toml -p semio-hub-stdio-xml-valid-editor-registration -p semio-hub-stdio-xml-valid-viewer-registration -p semio-hub-stdio-json-i-json-editor-registration -p semio-hub-stdio-json-i-json-viewer-registration
repo cargo --lang=en --store=shared --configuration=prototype -- check -j 2 --manifest-path /Users/ueli/Documents/semio/🌎️hub/Cargo.toml -p semio-hub-stdio
```
Then the composition test (`🧩️composition/🧪️tests/🧱️production-preparation`) and `repo composition prepare` for the stdio composition (must produce no diff), and the original `repo` gis3d launch to read the new `peakRssBytes` per unit from `units.json`. Peaks above 1536 MB for one app crate mean the single-app floor is the limit; then add that crate to a carving family instead of splitting further.

## Scripts (kept)

`GIS-PLUGIN-END-TO-END/oversized-crate-carving/`: `carve_lib.py`, `carve_gis_hub.py`, `carve_stdio_apps.py`, `carve_stdio_sources.py`, `carve_snapshot.py`.

## 4. semio-plugin-instance-docs source boundary (262324 of 262144 bytes)

Cause: one crate held both instance components, `MediaTransfers` (render, lease, media-download, dispatch, close-ladder, instance-root, checkpoint) and `EnvelopeJobs` (ingress, time-travel, envelope-ladder, command-routes, maintenance ladder, archive loads). Inherent impls must live with their type, so the cut follows the type.
- New crate `semio-plugin-instance-docs-envelope` at `🧵️instance/📄️docs/🦠️envelope` (`🦀️.rs`, `📦️packages/🦀️rust/Cargo.toml`, `📥️staging/…`): `EnvelopeJobs` struct and impl, ingress (with its test), time-travel, envelope-ladder, command-routes, the maintenance ladder, and the `EnvelopeJobs` half of typed-operations. About 130 KB, 50 percent of the limit; the docs crate keeps about 136 KB, 52 percent.
- The one `MediaTransfers` method in the maintenance ladder (`retire_document_archive_envelope`, no `self`) became a free generic function of the envelope crate; its two callers use it.
- The docs crate re-exports `EnvelopeJobs`, `docs_ingress` and `docs_maintenance_ladder` explicitly (clients import these paths); the unused `docs_time_travel`, `docs_envelope_ladder`, `docs_command_routes` mounts are gone. The `artifact-app-testing` feature forwards to the new crate.
- Registered: root `Cargo.toml` and `🧰️framework/Cargo.toml` members, `📋️build-owners.json`, 176 `Cargo.lock` files that carry the docs crate (new package plus the dependency edge). Source path references updated in `📋️callers.json`, `📥️effect-admission.test.ts` and the ShellHost document-load gate comment.
- Imports were not pruned (trait imports cannot be pruned textually): expect `unused_imports` warnings in both crates until a cleanup pass.

Verify:
```
repo cargo --lang=en --store=shared --configuration=prototype -- check -j 2 --manifest-path /Users/ueli/Documents/semio/Cargo.toml -p semio-plugin-instance-docs-envelope
repo cargo --lang=en --store=shared --configuration=prototype -- check -j 2 --manifest-path /Users/ueli/Documents/semio/Cargo.toml -p semio-plugin-instance-docs
repo cargo --lang=en --store=shared --configuration=prototype -- check -j 2 --manifest-path /Users/ueli/Documents/semio/Cargo.toml -p semio-plugin-instance-typed-ops -p semio-plugin-instance-ladders -p semio-plugin-time-travel-turns
```
(the dependants that import `docs_components`, `docs_ingress` and `docs_maintenance_ladder`). The source-boundary admission runs before rustc, so the first two commands show immediately whether both crates are under the limit.

## 5. Other plugin crates near their boundary

`oversized-crate-carving/scan_boundaries.py` (approximate closure scan, `#[cfg(test)]` mounts excluded, limits from each manifest) over the plugin tree lists, at 95 percent or more of 262144 bytes: `semio-plugin-host-guest-runtime` 99.9 percent, `semio-plugin-host-wake` 98.8 percent, `semio-plugin-decl-app` 95.2 percent. Next below: `semio-plugin-decl-views` 93.7, `-window-config` 92.8, `-job` 92.6. They were NOT split here: their modules are entangled through `use super::*` and inherent impls (guest-runtime), or through `super::`/`crate::` receipts shared between the driver policy tree and the wake root (wake), so a blind split would not be compile-correct without a build. Recommended cuts: wake: carve `📃️policy` (about 200 KB, history alone 92 KB) into `semio-plugin-host-wake-driver-policy` after moving the receipt types it names into `semio-plugin-host-wake-policy`; guest-runtime: carve `🤖️mock-guest-runtime` plus `🎛️guest-runtimes-and-test-doubles` (testkit) into a `-testkit` crate; decl-app: needs its own inspection.

## 6. The three near-limit plugin crates

### semio-plugin-host-wake (98.8 percent): split
Cause: the wake crate compiled the receipt ledger, the embedding root and the whole driver policy tree (policy, operation, guest escrow/history/bootstrap, about 230 KB) in one unit. The policy tree needed three things of the wake root (the receipt vocabulary, `GuestRelayOriginalRoot`, `GuestRelayAdmissionFailure`), and the root needed `GuestRelayAdmissionFailure` from the policy tree, so a plain cut would have been a cycle.
- New shared crate `semio-plugin-host-wake-root` (`🔔️wake/🎟️root`, lib `🎟️root/🦀️.rs`, about 23 KB): the embedding root, plus the moved `GuestRelayWakeTurnGrant`, `GuestRelayWakeReceipt`, `GuestRelayWakeReceiptReceiver` and `GuestRelayAdmissionFailure` (with its `From` impls and `RetireOwned` derive).
- New crate `semio-plugin-host-wake-driver` (`🔔️wake/📃️policy`, lib `📃️policy/🦀️.rs`, about 229 KB, 87 percent): the policy tree. `use crate::`, `super::GuestRelay...` and `super::super::GuestRelayRootPolicy` crossing the old boundary became explicit imports from `semio_plugin_host_wake_root` and `semio_plugin_host_wake_policy`; `GuestRelayAdmissionFailure` is re-exported from the operation module.
- `semio-plugin-host-wake` keeps the receipt ledger and re-exports exactly the previous public names from the two new crates (same list, so clients are unchanged). The wake manifest depends on both; `[[test]]` targets stay.
- Registered: root and framework `Cargo.toml` members, build owners, every `Cargo.lock` that carries the wake crate (new packages plus edges).
- The driver crate is still 87 percent: the guest `history.rs` alone is 92 KB and imports `super::` items of its siblings; carving it needs the escrow/ledger types moved down first.

Verify:
```
repo cargo --lang=en --store=shared --configuration=prototype -- check -j 2 --manifest-path /Users/ueli/Documents/semio/Cargo.toml -p semio-plugin-host-wake-root
repo cargo --lang=en --store=shared --configuration=prototype -- check -j 2 --manifest-path /Users/ueli/Documents/semio/Cargo.toml -p semio-plugin-host-wake-driver
repo cargo --lang=en --store=shared --configuration=prototype -- check -j 2 --manifest-path /Users/ueli/Documents/semio/Cargo.toml -p semio-plugin-host-wake --tests
```

### semio-plugin-host-guest-runtime (99.9 percent, 154 bytes of headroom): not split
Findings: the closure is the ten runtime modules plus `snapshot_call` (42.5 KB), `component-codec` and `instance`. They share one flat namespace through `use super::*`, and the biggest pieces are inherent impls on `GuestRuntimes` (escrow, unit, job-crossing, snapshot, instance), which must stay in the crate that defines `GuestRuntimes`. `GuestInstanceState` has `Mock`, `Owned` and `Wasmtime` variants and `GuestRuntimes` has the cfg-gated mock and recording variants plus calls into `mock_job_call`, so the mock cannot move to a `-testkit` crate (core would depend on its own double) and the wasmtime half cannot move downstream (core names `WasmtimeInstanceState`). The only leaves (`component-codec` 4.5 KB) free 2 percent, too little to matter.
Required redesign, then split: (1) make the runtime variants of `GuestInstanceState`/`GuestRuntimes` a boxed `dyn GuestBackend` at the boundary (this also removes the monomorphisation bloat), (2) turn the inherent impls into extension traits or move them next to a lower `GuestRuntimes`, (3) then carve `-wasmtime` and `-testkit` crates. Until then the crate sits 154 bytes under its limit: any edit to it will trip the boundary, so the next change must start with step 1.

### semio-plugin-decl-app (95.2 percent): not split
Findings: 65 KB is the single `ArtifactApp` trait file; the tool contract tree (about 100 KB in `📜️declaration/👷️job`) names `crate::ArtifactApp`, `crate::completion_fault`, `crate::owned_context`, `crate::app_emission`, and `ArtifactApp` names the contract (`tool_contract`, `completion_retirement`, `media_contract`, `operation_progress`) in its method signatures, so the two halves are mutually recursive. The remaining `🛬️lifted` modules (retirement, media-export) are named by `ArtifactApp` too. No downstream-only chunk above 10 KB exists. A split needs the contract value types (faults, completion, retirement, media-export request/outputs, about 50 KB) moved into a lower crate that does not name `ArtifactApp`, which in turn needs `A: ArtifactApp` bounds replaced by narrow traits in those types; that is a design change, not a mechanical carve.

## 7. Redesign requests for guest-runtime and decl-app: not started, staged plan

Sizing from the source (no edits made):
- guest-runtime: `GuestRuntime` has about 40 `async fn` methods with borrowed arguments (`&mut GuestInstance`, `&mut StepContext<'_>`, `EntityIdentityAuthority<'_>`); `GuestRuntimes` and `GuestInstanceState` are matched at about 139 sites in the crate and in the shard crate's tests (`GuestRuntimes::Recording(..)`, `GuestInstanceState::Mock(..)`), plus `semio-plugin-host` and `wasmtime-node-host` constructing `GuestRuntimes::Owned/Wasmtime`. Replacing the enums with a boxed backend needs every method as a boxed future with the exact lifetimes, `Mock/Wasmtime` instance state behind `Box<dyn Any + Send>` downcasts, and moving the escrow, unit, job-crossing, snapshot and instance inherent impls onto whichever crate keeps `GuestRuntimes`.
- decl-app: the contract value types name `A: ArtifactApp` in their generic signatures (retirement, media-export request, completion, fields); lowering them means introducing narrow traits for what each uses from `ArtifactApp` (`Snapshot`, `Mutation`, document schema, retirement hooks) and re-bounding about 20 generic functions and their callers in the instance crates.

Neither can be made compile-correct by reading alone at this size; a wrong guess breaks the whole plugin host. Staged plan, each stage one `repo cargo check` of the stage's crates:
1. guest-runtime: (a) add `trait GuestBackend` (boxed futures) next to `GuestRuntime`, implement it for `WasmtimeRuntime`, `MockGuestRuntime`, `RecordingRuntime`; (b) replace variants `Wasmtime/Mock/Recording` by `Backend(Arc<dyn GuestBackend>)` and `GuestInstanceState::{Mock,Wasmtime}` by `Backend(Box<dyn BackendInstance>)`; (c) update the shard tests and the two product callers; (d) move wasmtime modules and the mock plus recording double into `-wasmtime` and `-testkit`; (e) move the inherent impls.
2. decl-app: (a) extract `semio-plugin-decl-contract` with the value types and a `ContractApp` trait holding the associated types they use; (b) make `ArtifactApp: ContractApp`; (c) re-bound callers; (d) move modules.
Decision needed: permission to run one `repo cargo check` per stage on the shared lane (the "no cargo" rule makes stages b and c unsafe), or a green light to do both redesigns unverified.
