# CAD Component Stdio Closure

The active production component build is pinned to snapshot `sha256:63d8848e1a09d78c3b96f6b5c282d474180ef86ec9f42cb6679be262a1608a46`; its log `🗑️generated/cad-obj-frozen-component-build-after-disk-recovery.log.gz` records the real `wasm32-wasip2` component build and a compiler-artifact for `semio-s-artifact-stdio-semio-graph-mut-fixture-tests` with `profile.test: false`. Frozen Cargo.lock and every corresponding frozen normal dependency manifest establish the path `semio-hub-cad-component → semio-hub-cad → semio-s-artifact-stdio-semio → semio-s-artifact-stdio-semio-graph → semio-s-artifact-stdio-semio-graph-mut-fixture-tests`.

The graph crate contains no reference to that fixture dependency; the fixture mounts its own actual fixture tests only under `#[cfg(test)]`. The unused graph `[dependencies]` edge was removed. Its crate, package entries, source, standalone workspace member and all graph runtime registrations are retained. The exact graph edge was removed from each of the 44 lockfiles listed below, with no package nodes removed. Python `tomllib` compared frozen versus current graph reachability in every listed lock: all 44 lost the fixture; 42 lost only that name and gained nothing. The CAD and gismap lock graphs also gained `semio-framework-replication-retained-span` relative to the old snapshot, an independent concurrent change preserved by this edit. Independent Bun TOML parsing verified the edge absent and fixture package retained in all 44, and verified the edited manifest. No Cargo resolution or compiler build was run, so Cargo `--locked` normalization and a current owned Wasm rebuild remain unverified.

The broader stdio dependency is not simply a test fanout: the CAD editor and viewer import `SemioMembers`, whose closed runtime roster binds 18 dialect member implementations, including CAD, graph, image, model and others. No broad reduction was made.

The pending corrected component build and any receipt produced from it predate this cleanup and remain valid only for their pinned source. They must still be evaluated; they do not prove this cleanup. A separately admitted current-source component rebuild is necessary for current closure proof.

Affected lockfiles:

- `✏️s/🧑‍💻dev/🧩️composition/Cargo.lock`
- `✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock`
- `✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/Cargo.lock`
- `✏️s/🔌️plugins/🔱️trinity/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.lock`
- `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/Cargo.lock`
- `✏️s/🔌️plugins/🌊️flow/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/Cargo.lock`
- `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/Cargo.lock`
- `✏️s/🔌️plugins/🕸️dag/🗿️artifacts/🕸️dag/Cargo.lock`
- `✏️s/🔌️plugins/🕸️dag/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/✉️base/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📜️docx/Cargo.lock`
- `✏️s/🔌️plugins/💡️reasoning/🗿️artifacts/🔌️wires/Cargo.lock`
- `✏️s/🔌️plugins/💡️reasoning/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🎬️sequence/🗿️artifacts/🎬️sequence/Cargo.lock`
- `✏️s/🔌️plugins/🎬️sequence/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer/Cargo.lock`
- `✏️s/🔌️plugins/✒️writer/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🎞️animate/🗿️artifacts/🎬️presentation/Cargo.lock`
- `✏️s/🔌️plugins/🎞️animate/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/Cargo.lock`
- `✏️s/🔌️plugins/📜️imperative/🗿️artifacts/📜️procedure/Cargo.lock`
- `✏️s/🔌️plugins/📜️imperative/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/Cargo.lock`
- `✏️s/🔌️plugins/🪵️sourcing/🧩️extensions/🪵️beams/Cargo.lock`
- `✏️s/🔌️plugins/🪵️sourcing/🧩️extensions/🧱️slabs/Cargo.lock`
- `✏️s/🔌️plugins/🪵️sourcing/🧩️extensions/🪟️windows/Cargo.lock`
- `✏️s/🔌️plugins/🪵️sourcing/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/Cargo.lock`
- `✏️s/🔌️plugins/📋️forms/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/Cargo.lock`
- `✏️s/🔌️plugins/🏛️architect/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/➗️mathematical/🗿️artifacts/➗️equation/Cargo.lock`
- `✏️s/🔌️plugins/➗️mathematical/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/Cargo.lock`
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/Cargo.lock`
- `✏️s/🔌️plugins/🧩️puzzle/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/📖️playbook/🗿️artifacts/📖️playbook/Cargo.lock`
- `✏️s/🔌️plugins/📖️playbook/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/Cargo.lock`
- `✏️s/🔌️plugins/🔋️energy/🏭️bridge/Cargo.lock`
- `🌎️hub/Cargo.lock`

## Deferred Cargo lock normalization proof

One bounded owner is armed as PID 62266 (tool session 45759), with durable status in `🗑️generated/cad-locked-metadata-watch.log`. It waits for the named existing Wasm, private browser and paid-root process owners to terminate and for a fresh enforcing warden with no memory hold. It then invokes the normal, capacity-admitted `repo cargo --store=shared --configuration=prototype --parallelism=1 -- metadata --locked --format-version 1` once for Hub and once for the stdio workspace, sequentially and without compilation. Each invocation has a one-hour bound and records stdout and stderr independently.

A pass requires exit zero, a valid full Cargo metadata document, and a consistent repo source-snapshot receipt whose frozen graph manifest, owning workspace manifest and lock bytes match hashes captured before launch. The witness validator accepted the known prior snapshot and rejected a deliberately mismatched hash. The watcher script parsed successfully. If a normal resolver refuses, times out, or does not yield this source witness, it records a refusal rather than a pass. Neither proof has run yet.

Separately, the frozen build's XML test-named crate is intentionally on the current production path. It owns actual XML text and binary IO modules and exposes them through the production XML facades. Removing that edge would break the current API. XML tests-3 is a distinct, unverified cleanup candidate. Its XML manifest edge has no apparent direct consumer, explicit features or build script, but shared default features still require Cargo normalization proof. Seventy locks record that edge, and the static reachability check shows one semio package would be dropped with all other names still reachable. No XML source or lock was changed.

## ZIP fixture edge and unreachable lock records

The active frozen Hub CAD Wasm build compiled `semio_s_artifact_stdio_zip_tests` as a normal Stdio dependency. The ZIP production crate has no Rust reference to it. Its authored composition names production ZIP apps and factories, and its normal dependencies already contain all 29 dependencies of the test package with the same settings and resolved paths. There is no test-crate feature selection or build script. Its ZIP workspace membership and explicit Rust package test command remain in place.

I removed the production edge from the ZIP manifest and its exact edge in 63 lockfiles. The 62 outside workspaces do not contain the standalone fixture or refer to it elsewhere, so I removed only its unreachable package record there. ZIP itself retains the fixture package. I also pruned 42 unreachable records for the graph fixture from the earlier edge cleanup. Stdio retains that standalone fixture. Every pruned record had no other incoming dependency and no otherwise unreferenced dependency entry.

Python TOML validation compared every changed document to its expected exact structural edit. Independent Bun TOML verified all 63 ZIP locks and that both test records remain only in their intentional workspaces. Scoped diff whitespace checks passed. The pending repository Cargo lock-resolution owner and fresh build still have to prove current compiler behavior. The active frozen build predates these edits.
