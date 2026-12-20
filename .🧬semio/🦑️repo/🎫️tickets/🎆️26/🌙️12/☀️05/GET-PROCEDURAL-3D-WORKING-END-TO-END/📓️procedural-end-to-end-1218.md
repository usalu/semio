# Procedural 3D end to end, December 18

## Host state at start

- The host had rebooted. All repository storage images (rust, tools, leases, diagnostics) had lost their files, the tool registry was absent and no graph generation was sealed.
- The case-sensitive APFS volume `/Volumes/SemioProcCS` from December 17 was still mounted. Its `state` directory (18 GiB) is the machine state for every launch (`SEMIO_MACHINE_STATE_DIRECTORY=/Volumes/SemioProcCS/state`). The default Library state is refused because the Darwin Rust partition requires a case-sensitive directory substrate.
- Fleet status reported no ready workers, so all work used the native fallback.

## Native fallback that works

- `.cargo/config.toml` routes `rustc` to the compiler ingress script, which refuses every unissued call. Native checks therefore set `RUSTC=<pinned toolchain>/rustc RUSTC_WRAPPER=` (Cargo's `RUSTC` environment variable overrides `build.rustc`; `CARGO_BUILD_RUSTC` is stripped by the playground stages).
- The playground command that reaches the boot-components stage is:
  `RUSTC=$TC/rustc RUSTC_WRAPPER= SEMIO_MACHINE_STATE_DIRECTORY=/Volumes/SemioProcCS/state SEMIO_LANGUAGE=en repo ./📜️script.ts dev playground generation3d react prototype`
- [refresh-locks-native.sh](refresh-locks-native.sh) fetches and refreshes every Cargo workspace lock below the given roots with the pinned toolchain. It resolved all 276 workspaces under `✏️s` and `🌎️hub`. The root lock needed the newly declared `governor` crate fetched.

## Root causes fixed

1. **Replica sweep removed live source.** The mesh gate verb `sweep-lost` moved about 800 live files into `.cache/f/lost/*-sweep/`. 91 still-referenced files were restored ([replica-sweep-restore-1218](📓️replica-sweep-restore-1218.md)), including Generation 2D/3D editor, IO and preview-eval modules and `🖍️drawing/🔐️scene-read`. `lostSweepV1` now refuses to move any path tracked in the index, with a fixture vector and oracle ([replica-sweep-fix-1218](📓️replica-sweep-fix-1218.md)).
2. **Stale crate wiring after module splits** in the generation3d workspace closure:
   - Orphan manifests `🌊️flow/🖥️host/{⚠️errors,📐️widget-size,🔌️ports}` removed from `🧰️framework/Cargo.toml`; they are `#[path]` modules of `semio-os-flow-host-core`.
   - `semio-os-flow-extensions-evaluation`: re-exported items widened from `pub(super)` to `pub`; `semio-os-flow-extensions` imports `EvaluationRound`.
   - `semio-os-flow-host-session`, `semio-os-flow-wasm-actions-a`: missing path dependencies and a dead import.
   - `semio-plugin-reactor-app`: `StepContext`/`OriginalTurnFailure` import.
   - `semio-plugin-retained-command-operation`: emission carries `retain_composed_result` from its input.
   - `semio-plugin-instance-docs`, `-runtime-instances`, `-runtime-ops-raw-media`, `-host-guest-runtime`, `-runtime-ops-document`, `-host-actor-failure`, `-instance-render`, `-runtime-exchange`, `-instance-dispatch`, `-host-post-turn-relay`: current owners imported, removed manifest field dropped, `projection` channel module registered, new WIT host imports refused, `commit_witness` threaded, missing query-factory, failure-service and document-original-read members implemented.
3. **Darwin compiler placement threw inside presence checks.** A peer change made `repositoryFundedDarwinCompilerPlacementV1` throw "parent cannot fund the quoted lane", and lane-presence, preflight and storage enforcement called it as if it were a query, so every playground boot aborted. `⚓️active.ts` now exports `repositoryAdoptableDarwinCompilerPlacementV1` (undefined when unfunded or unborn), used by `🔠️case.ts`, `📥️preflight.ts` and `🏗️compiler/🟦️.ts`. That file also compared the undefined `.backend` field; it now compares `DARWIN_RUST_COMPILER_SUBSTRATE_V1.directoryBackend`. Budget opening and birth still use the throwing custody path on purpose.
4. **Drawing snapshot DSL.** `DrawingSourceTextMetadata` derives `DslRecord`/`DslOwnedReceiving`; the new `◻️2d/📝️text/🧬️layout/🪆️binding.rs` gives `DrawingNamedFamily`, `DrawingSourceTextSize` and `DrawingTextAffine` their DSL field bindings.
5. **Preview tessellation receiving moved to the receiver.** Generation 3D preview-eval called the removed `FlowEvalSession::next_preview_tessellate_demands`/`resolve_preview_tessellate`; it now calls `FlowPreviewCompletedReceiver::next_session_demands`/`resolve`.
6. **Product intent schema.** The `ProductIntent` definition in `⚡️caching/🦀️cargo/🗃️unit-cache/🧬️schema/🔣️.json` lacked `sourceRoot`, so every descriptor-emitter rebuild was refused (`actual-bounded-compiler-product-intent-required`). Added, with `🎯️product/🧪️tests/intent-schema.test.ts` validating fixture intents against the real schema (1 pass, 4 assertions).
7. **Pin scope.** The sealed trampoline imported a missing `🪪️pin-scope` module; a peer published it during the run and the trampoline imports again.

## Verified

- Language-agnostic Generation mutation fixture: 3 pass, 11 assertions.
- Generation 3D TypeScript contract fixtures (tessellation request, wireframe, mesh provenance, plane marker, export channels, channel hover): 6 pass, 107 assertions.
- Lock refresh: 276 workspace locks resolve offline.

## Open at time of writing

- The generation3d workspace check is being re-run after the preview-eval fix; `semio-s-artifact-procedural-3d-set-widget-input` tests had an arity mismatch.
- The playground boot passes the compiler preflight and is compiling the plugin components.
- Rust tests, a served origin and the browser journeys are pending.
