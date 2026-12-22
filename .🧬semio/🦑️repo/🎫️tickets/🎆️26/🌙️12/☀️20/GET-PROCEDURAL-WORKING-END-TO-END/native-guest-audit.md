# Native Guest Fixture Audit

- `Guest::poll_measured` hands a local event option to `poll_kernel` then drops it. The reactor only selects the event when prior port retirement permits and reports an unconsumed event as pending. The fixture must retain and retry pending input; otherwise lifecycle messages can be lost.
- `measure_idle` counts `last_turn_more_work_sources().any()` rather than the returned status. Reactor MoreWork includes pending events and task executor work which its diagnostic sources do not record, so this counter can miss a MoreWork turn. Count `TurnStatus::MoreWork` and retain the sources for diagnostics.
- The current `poll_kernel` signature matches the native guest fixture. `ActorInstanceLifecycleReceipt` is Copy, so reuse after destructuring is valid. `resolve_ready` panics on a Pending future; whether the particular native reactor turn can yield remains unverified.
- Both preview arming paths accept `plugin_render` returning `Ok(None)`, which means the original render or tree receive has not finished. Four pending results can be mistaken for an armed preview; boundedly retry until `Ok(Some(()))`.

## Shared Preview Fixture Review

The latest shared `arm_preview` retries `Ok(None)`, retires reported failures, preserves its fixture identity across each load, and imports `ArtifactEditor` for the 2D examples. The hub manifest declares the used 2D and 3D dependencies, and `OriginalFixtureCaller::maximum_turns` exists. The latest source inspection found no definite compile/type mismatch or proven ownership violation in the shared fixture. The Rust check remains capacity-blocked; this is not a compile or runtime verdict.


### Stdio artifact umbrella dependency scan

Read-only run `20261221T014543010Z-47651-y15uun` compared `semio_s_artifact_stdio_*::` references in each immediate stdio artifact umbrella root library against its declared dependencies. The only missing direct dependency found was the reported `semio_s_artifact_stdio_gltf_formats` in `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/📦️packages/🦀️rust/Cargo.toml`. This is a bounded source scan, not a type check and does not cover nested modules or other crate namespaces.


### Guest cut 7ebe7d0b0e33 drift

Source-cut comparison `20261221T022017951Z-9401-fcwvgp` and changed-edge inspection `20261221T022028678Z-9680-n6e0t0` covered the glTF, stdio semio mesh and lifted media-export changes. In run wb9QiMX the actual unit graph includes glTF and both changed mesh import/export units for wasm32-wasip2, with `default` and `dwg` enabled in both mesh units; thus the newly DWG-gated conversion functions remain present for this build. At sampling `20261221T022057444Z-10312-rlm4qv`, the cargo JSONL contained no compiler-message errors. Unit-graph membership does not prove a unit finished compiling. The changed media-export construction calls match the existing sibling media-export owner; no definite additional mismatch was found by this bounded inspection.


### Describe publication destination and registry input

`describeComponentsV1` passes `describeMode:write`; component driver stage chooses the live repository as target root when the Original authority source root is that repository and no retained/prepared target override is supplied. `--snapshot-sources` or `--snapshot-root` selects the compiler source cut but does not itself set `sourceTargets`; the latter validates and holds the managed cut. Therefore an ordinary live-Original describe publishes the emitted pair at the live owner root, while a non-live Original source authority changes that conclusion. Registry discovery reads owner-root JSON (`📇️registry/🔎️discovery/🟦️.ts:261–272,335`); strict verification reads both owner-root JSON and pack (`✅️catalog-verification/🧬️descriptor-pair/📁️filesystem/🟦️.ts:13–19`). Publication success and catalog regeneration remain to be observed.


### Isolated native Cargo placement

The native `repo cargo` owner creates isolated compile scratch under `launch.store()/u/isolated/<nonce>` and binds target, build and temporary directories there only after normal compiler session custody (`⌨️command/🦀️cargo/🦀️.rs:130–146,223–236`). Scratch is removed on exit. Repository README line 656 likewise places lanes in the issued Rust image. Thus `--store=isolated` is not a separate physical compiler volume and does not provide a route around the native compiler-partition receipt prerequisite. No build was started.


### Native plain-store fallback (supersedes physical placement assumption)

Installed native Cargo reported the authored Darwin absent-partition fallback in run `20261221T023012410Z-25354-w7iful`. The native session owner (`🛤️session/🦀️.rs:417–440,461–488`) tries mounted partition custody first and, only for declared absent/case reasons with fallback enabled, admits the normal launch against non-dedicated machine-state `.cache/b/r/m`; it keeps the launch ledger, capacity/session and ordinary request receipt handling. This is not limited to metadata requests. Read-only stat run `20261221T023050828Z-26190-9nzqwf` found that path on device 16777229 with about 22,732 MiB free, distinct from compiler mount device 16777247 with about 7,521 MiB free at sampling. Host capacity and disk policy still apply, and a successful metadata fallback does not prove that native tests can be admitted or complete. No job was started.


### Direct catalog publication entrypoints

The authored `@semio-tech/s-dev-composition` target runs, from `✏️s/🧑‍💻dev`, `repo ./🧩️catalog/📣️publication/📜️script.ts generate`; `check-generated` uses the same script with `check`. The router receives the Original invocation and invokes the same `GenerateScript` and `CheckGeneratedScript` classes as the target. Generate publishes the catalog and observation receipt; check rerenders and compares the output inventory and bytes. A direct script call does not execute target dependencies. The declared generate prerequisites are `repo ./📜️script.ts stdio-format-claims` from the dev directory and `repo ./📜️script.ts channel-version check-descriptors` from `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript`; check-generated depends on `repo ./📜️script.ts stdio-format-claims check` from the dev directory. Generate uses exclusion mode and can withhold stale or invalid plugins; check only checks generated bytes, while the same publication script’s `verify` invokes the stricter gates. No generation or checks were started in this audit.


### Direct session and React preparation owners

Inferred plugin-registry session targets use cwd `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry`, commands `repo ./📜️script.ts session generation2d` and `repo ./📜️script.ts session generation3d`, with target environment `SEMIO_PLUGIN_CATALOG=/Users/ueli/Documents/semio/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated` and build mode from the ordinary invocation. They depend on the dev catalog generator and source descriptor pairs of the runtime closure. Session validates that the variant exists in the projection and uses the exact Original checkout, normal products store, scratch and destination custody.

React preparation uses cwd `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript`, commands `repo ./📜️script.ts prepare generation2d react prototype` and the corresponding `generation3d` command. The inferred target requires the session, web support, infinite fonts, renderer engines, variant engines and boot components. The owner validates the catalog and session, staged component identities, vendor and worker, selected engine packages and font artifact. Direct script calls do not execute graph prerequisites. No preparation or compilation was started.


### Exact-cut browser journey preparation

The held snapshot digest is `7ebe7d0b0e33aecb5a657b65c2c33dfd48169ebd21517b94fd3d5e514667323b`. Current request schema admits `repo dev playground generation3d react prototype --source-cut=<digest>` as the normal retained-cut build route. `🎮️playground/📸️prepared/🟦️.ts:100–109,140–164` holds the retained catalog and source, seals its prepared Cargo selection, builds the browser boot closure, publishes prepared activation and serves. It may use normal build cache, but does invoke the owned Cargo build route. The cold `--serve-existing --source-cut=<digest>` successor requires keyed boot completions and keyed models for the same cut; the model reader verifies its recorded sources against that cut. Lazy demand can materialize Browser output from an already keyed model without Cargo, but cannot supply the initial missing keyed boot completions. No public owner command for adoption of the unkeyed model was established.

At audit time the source-cut request schema includes generation3d but omits generation2d, so neither generation2d exact-cut producer nor cold route is admitted without a coherent schema change. No stale-serve override, build, adoption or write was attempted.


### Retained server journey execution

`JourneysScript` currently has no source-cut or origin option. It always activates and reads an unkeyed runtime receipt and ordinary instance layout, so its campaign cannot honestly attest the keyed retained server. Its normal test-file child sets `SEMIO_TEST_SERVICE_ORIGIN` and `SEMIO_TEST_FILE_OFFLOAD=never` for local execution. Each authored journey registers separate English and German tests (`osDevJourneyTestsV1`). Once the retained owner has authenticated readiness, and only while that same server remains alive, the following commands reproduce the owner’s local test-file shape with its actual loopback port:

```sh
SEMIO_TEST_SERVICE_ORIGIN=http://127.0.0.1:<verified-2d-port> SEMIO_TEST_FILE_OFFLOAD=never repo test-file --json -- \
  '✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🌀️generation2d/🧪️tests/🏔️mount/🟦️.ts' \
  '✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🌀️generation2d/🧪️tests/📚️examples/🟦️.ts' \
  '✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🌀️generation2d/🧪️tests/✏️edit/🟦️.ts' \
  '✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🌀️generation2d/🧪️tests/📤️export/🟦️.ts'

SEMIO_TEST_SERVICE_ORIGIN=http://127.0.0.1:<verified-3d-port> SEMIO_TEST_FILE_OFFLOAD=never repo test-file --json -- \
  '✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/🧪️tests/🏔️mount/🟦️.ts' \
  '✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/🧪️tests/📚️examples/🟦️.ts' \
  '✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/🧪️tests/🔍️inspection/🟦️.ts' \
  '✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/🧪️tests/🧊️evaluate-mesh-workbench/🟦️.ts' \
  '✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/🧪️tests/📐️evaluate-box-fillet/🟦️.ts' \
  '✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/🧪️tests/✏️edit/🟦️.ts' \
  '✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/🧪️tests/↩️undo-redo/🟦️.ts' \
  '✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/🧪️tests/📤️export/🟦️.ts'
```

The retained successor callback authenticates `{pid,sourceDigest,owner,port}` and checks the retained source and completion group before acknowledging the child. Preserve that actual authenticated identity, matching digest and live port alongside the test-file JSON and both locale outcomes. A manually selected origin is not itself proof of identity, and this route does not create the journey campaign’s source/publication receipt. The callback is an owner API; whether the direct CLI prints all fields is not established by this inspection. Do not execute if readiness identity, the current server lifetime, or keyed boot completions cannot be established.


### Correction: retained cold successor is not wired

The earlier description of `--serve-existing --source-cut=<digest>` as a working public cold route was incorrect. Source search `20261221T042302057Z-93753-n8cn9z` found only the cold successor definition and unit-test references, no production caller. Live `dev/🟦️.ts:69–95` sends every source-cut request to `withPreparedPlaygroundCutChildV1`, independent of `serveExisting`; the compiler-captured entry also calls prepared directly. The successor’s internal ready callback receives `{pid,sourceDigest,owner,port}` only after authenticated ACK and source/completion recheck, but no current production caller exposes that callback. It is not evidence that the CLI emits those fields.

A potential narrow implementation is a live-Original dispatch for the exact cold predicate inside existing runtime custody, with an explicit bounded readiness representation and tests, also accounting for the separate captured entry. This remains an unimplemented design; existing keyed completion, source and model custody checks must remain intact. No source was edited.


### Standalone checkout capture contingency

The authored checkout snapshot script supports `repo '🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/📜️script.ts' capture --workspace=/Users/ueli/Documents/semio` and prints its managed root and digest. Its default captures the 18 declared closure roots and does not request omission of generated outputs. This is not equivalent to a retained playground cut on the current checkout: read-only run `20261221T044612924Z-31103-ci7jsq` applied the playground owner’s root exclusion rule and found 71 current entries, 53 beyond that default. The retained playground owner requires exact root entries, verified digest/origin and strict links, and uses the selected catalog in the held cut. An explicit entries list is supported, but matching catalog freshness, all links and protected Cargo lock settlement was not established. The normal fresh playground source-cut owner remains the established route. No capture was run.
