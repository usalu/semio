# Layout end to end: December 21 session

## Starting state

- `repo examples verify layout` exits 0.
- The live journey (playground boot, A1–A11, persisted mutation, export) had no current outcome. The `wYVHndp` build and the acceptance watcher from the morning were no longer running.

## Tooling repairs that blocked every route

- **Root command registry.** `📜️script.ts` had gained a `components` loader without a registry row, so every `repo ./📜️script.ts …` call refused with `root-command-loaders-must-match-the-registry`. I added the `components` row (`ComponentsScript`, requires `dependencies`, EN and DE help) to `🎛️commands/🗂️registry/🔣️.json`.
- **Registry test leak.** The staged MCP provisioning test failed because the Python-environment fixtures leaked a fake interpreter into the machine-wide environment cache. Both tests now remove their planned environment directory. All 72 tests pass.
- **Lost updates.** Replication left several files with older content than their importers expect:
  - `ArtifactApp` was missing `document_query` and `prepares_original_archive_media`. Both are restored in `🧩️app/🎛️artifact-app-trait/🦀️.rs`.
  - `PluginApp` was missing the `document_query` default, now added in `⚛️reactor/🔌️app/🦀️.rs`.
  - `admit_archive_abandon` in `🎞️command/📥️custody/🛂️manifest/🦀️.rs` had a stale signature. It now follows the newer exchange caller and the `archive-admission.json` fixture: the grant is checked before preparation, and a prepare fault keeps its type.
  - Native storage `💾️storage/🟦️.ts` is being reconciled separately.
- **Native storage reconcile.** `💾️storage/🟦️.ts` now combines the new journal progress and reentry features with HEAD's `settleVerifiedNativeStorageChildV1`, the `verify` forwarding, the `LeaseOrderErrorV1` grant refusal and the settled no-append readers. Both funded-receipt callers in `🧹️cleanup/🎛️command/🟦️.ts` now await the four-argument reader with a real control. New test: `receipt-control.test.ts`.
- **Cargo planning limits.** The source-cut build stopped with `Closed compiler planning projection required: reason=count count=523` once the Layout component selection grew past 512 arguments. The TypeScript capture reads `⚙️cargo/🧬️schema/🔣️.json` (another worker raised the limits to 1536). The Rust twin `📸️capture/🕸️graph/🦀️.rs` hard-coded 512 arguments and 4096 UTF-16 units. It now reads the same `Protocol` constants through `include_str!`, measured in bytes like the TypeScript side. `semio-framework-repo-cargo-capture` passed 14 of 14.
- **Lost-export audit.** [The audit](LOST-EXPORT-AUDIT-20261221.md) ([script](lost-export-audit.py)) found 991 changed source files. At that moment none of them had dropped an export that is still referenced elsewhere.

## Layout native

- The repository Cargo ingress refuses with `stale-binary-contract`. The self-reinstall is blocked by an unwritten `🛠️dev/📸️cut/🔗️dependencies/📦️materialize` module from another worker. Native verification therefore used plain Cargo, with `CARGO_BUILD_RUSTC=$(rustup which rustc)`, an empty wrapper, and target and build directories under `🗑️generated/t`.
- **`metadata-index` tests.** They were missing their `RetainedCloneGrant` and `drive_reply`/`effect_turn` imports. These are now added, and 2 of 2 pass.
- **`io-step-background-geometry`.** The package root was also mounted as a `#[path]` submodule with `pub(super)` items. It is now a real library, consumed by the step background module, with workspace and `layout-io` dependency edges. Its fixture path is corrected, and 1 of 1 passes.
- **Framework plugin crates.** The library targets of `semio-plugin-instance-app`, `semio-plugin-reactor-extension-ingress`, `semio-plugin-runtime-exchange` and `semio-plugin-decl-surface` compile. Their test targets are not checked from the Layout workspace, because Cargo omits dev-dependencies of non-member packages.

## Layout TypeScript

- The behavior suite passed 39 of 39 through `repo test-file`.
- **`ajv` script input.** `repo run @semio-tech/layout-js:test` stopped in graph script-input inference on `ajv`, which resolves through the `node_modules` symlink into `.cache`. `ajv` is now in `nxAuthorizerInstalledPackagesV1` in `🔏️authorizers/🟦️.ts`, with a new installed-validator test.
- **Degraded cache image.** The next run stopped with "host cannot spare" the rust cache image. `📥️opening/♻️reset/🟦️.ts` now catches `ImageDegradedErrorV1` and falls back to a `directory-partition` backend, with a bilingual notice. New test: `degraded-image.test.ts`. It fails before the fix and passes after it.
- **`remoteEtaTextV1`.** This export had been lost from `🛰️remote-operation/📐️policy/🟦️.ts`. It is restored.

## Later repairs

- **Cargo dependency edges reapplied.** A stale overwrite at 20:54 removed the geometry crate's workspace and `layout-io` dependency edges, and the playground stopped with "Prepared manifest changed". I reapplied both edges, and `cargo check -p semio-s-artifact-layout-layout-io` passes.
- **Captured scheduler receipt.** Another worker's change in `🧰️native-helpers/🟦️.ts` imported `inspectCapturedSchedulerReceiptV1`, which `🔖️scheduler/🟦️.ts` never exported. That broke every bundle, including the playground stage and `layout-js:test`.
  - I implemented it to the existing `captured.json` table. It matches input digests by position, so a snapshot copy at another path still qualifies. It also checks the compiler identity, the executable stamps and the executable self-proof.
  - The existing inspector now reports a receipt without `semio-build-scheduler` as `executable-self-proof`, as its test expects.
  - Scheduler tests pass: 16 of 16, plus `receipt-inspection` 1 of 1.
- **Draw completion match.** The component build stopped because `draw-drawing-editor`'s completion match didn't cover `ArtifactToolCompletionValue::ArchiveMedia`. Another worker fixed it at 22:56. No other match on the enum misses the variant.
- **Pixels codecs dependency edges.** Codecs now re-exports the split `pixels-raster`, `-png`, `-jpeg` and `-image` crates, but its `Cargo.toml` had been reset to HEAD. I added the four path dependencies and forward `testkit` to `pixels-png/testkit`.
- **Manifests reset to HEAD.** The layout geometry edges were reset three times (20:54, 21:57 and 23:55). The [root-cause report](CARGO-MANIFEST-HEAD-RESET-20261222.md) traces this to the coordinator's disk sweep, `🧹️disk-sweep/🟨️.mjs` on `g1-server`.
  - The sweep republished HEAD over any worker manifest that differed from the coordinator and had been idle for 15 minutes, including edits that were never published.
  - It now republishes only bytes that match an earlier journaled put. The fixed code is live only once `g1-server` picks it up.
  - Blocker `g1-m17-310` is confirmed.
- **Compiler image storage.** The fixed 12 GiB `darwin-compiler-parent` image refused the Layout pass: it needs about 6.4 GiB (prediction plus the 2 GiB reserve).
  - The image was holding stale incremental lanes from failed or old-origin runs, ended component runs, and `registry/src`.
  - After a memory-admission tempfail, the in-invocation retry doesn't credit units the first attempt already finished. `retainedCreditBytesV1` exists but nothing calls it.
  - Worked around by removing the stale lanes and ended runs. Filed as blocker `g1-m17-312`.
- **Fleet stall.** Builds ran with `SEMIO_OFFLOAD=never`, because native-build staging otherwise sat waiting on fleet units.
- **Open note.** The playground logs a lock-order warning: `tools:descriptor-emitter` (rank 2) is requested while `native-storage-mapping` (rank 7) is held shared. It does not abort the run.

## Live journey

The source-cut playground run is in progress: `repo dev playground layout react prototype --source-cut`, log `🗑️generated/playground-1221f.txt`. The A1–A11 outcome will be added here.
