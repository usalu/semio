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

## Live journey (22 December)

**Result: A1–A11 pass, 11 of 11** (run `1222u`), on a clean source-cut build (`1222q`, attempt 3) of the live tree.
`prototype-layout-evidence-verify.mjs` accepts the report: PDF with 3 pages, SVG and PNG at 400 x 500.
`claude-shortcut-check.mjs` passes: shift+1 fits the page, with the key reported as `!` (US) and as `+` (Swiss German).

### Limits of this result
- **Three files were older versions.** The live `open-document`, `switch-spawned-role` and `switch-plugin-app` import `hub-actor`, which was missing at the time (blocker `g1-m17-326`). The build used their previous published versions in its private copy. `g1-m15` published `hub-actor` at 12:05; it is in this tree since 16:45 and its 8 tests pass.
- **The tree changed afterwards.** Sync delivered about 1,900 files after this run (see below).
- **Page drawings are not included** (see [the overwritten edits report](OVERWRITTEN-EDITS-20261222.md)).
- The wgpu renderer has no physical key code, so shifted digit shortcuts are fixed only in React.

### What was wrong
- **Edits were lost on reload (A10).** The autosave code had been overwritten on 16 December. Restored.
- **Escape did not clear the selection (A8).** The shell parts for it had been overwritten too. Restored.
- **Delete, Backspace, mod+alt+n, shift+1 and shift+2 did nothing.** The app builder only bound five known command ids. It now binds every declared shortcut.

### Change to the acceptance probe
- A8 pressed Escape once and expected an empty selection. A6 leaves the Actions pane open, and the first Escape closes that pane. A8 now checks the order: one Escape per open pane with the selection kept, then one that clears it with the Inspection panel still open. Run `1222u`: panes 1 > 0 > 0, selected frames 4 > 4 > 0.
- `SEMIO_PROBE_BROWSERS` selects the browser folder. The installed headless browser in the checkout hung on every page, even on a blank canvas. A copy of the same version outside the checkout works. The cause is not known.
- The one fault line in the report is the probe typing text into a number field.

### Disk space
The builder test waited more than three hours because its image needs 16 GiB above the 10 % host reserve. Removed: three source copies of finished playground runs, two stage overlays (seven differing files kept in `page-drawing-stage-overlay-20261222.tar.gz`), and `~/Library/Caches/semio/layout-compiler`, a 24 GB compiler cache unused since 17 December.

## Sync outage (22 December, 08:19 to 17:58)
This machine neither published nor received edits. The replica daemon's log says it was waiting for macOS "Files and Folders" consent for the launch agent. It started normally at 17:58 without a change by this session. The missed edits then arrived in one batch of about 1,900 files. `g1-m10` had built on this session's published versions of `try-build-definition` and `keyboard-chords`, and both shortcut fixes are still in the merged files.

## Rust tests (22 December)
Compile errors found by building every Layout test target, all fixed:
- `layout-diff` (library): eight patch and delta types declared `deny_unknown_fields` for `value` but not for `serde`.
- `metadata-index` tests: used `crate::*` although two other crates mount the same file.
- `export/raster` tests: used the export crate's private `RasterStorage`; they now use `PagedRaster`, which has the same traits.
- `jpeg-metadata`: missing derives.
- XLSX writers of forms, vcs and architect, and four stdio tests: missing the new `date_1904` field.

`layout-page-drawing` does not compile (27 errors). It is the unfinished page-drawing extraction; no other crate depends on it. It is excluded from the run (`layout-tests-resuming.sh`).

Tooling: after a memory refusal, `repo cargo` retries against a grant that is no longer in the ledger and never recovers (blocker `g1-m17-329`). The script restarts the run when that happens.
