# GIS Status on December 6 at 15:30 CET

## Signed Hub on cut 9f0e90015c3d failed

The signed supervisor PID 69619 ran Cargo for 7,910 seconds and compiled 1,847 units. It failed in `semio-s-artifact-stdio-xlsx-base` with two errors:

- E0609 in `🧱️base/✏️editor/📋️clipboard/🦀️.rs:38`: `window.action_refs` no longer exists on `WindowKindDefinition`. The manifest type only keeps `actions`, and `action_refs` lives on the builder spec.
- E0061 in `🧱️base/✏️editor/🦀️.rs:479`: `render_artifact_tree_snapshot` was called with a fourth sheet-label argument. The function takes three.

Both call sites are already corrected in the live tree by other agents. The clipboard now binds only `interactions`, and the snapshot call passes three arguments.

## Relaunch

- `hub-release-check-1528.log`: a whole-Hub `repo cargo --configuration=release -- check` acts as a fast compile gate for the rest of the graph.
- `relaunch-signed-hub.sh`: captures a fresh signed cut with `capture-hub-source-cut.mjs` under a 1,280 MB grant. It starts `supervisor.mjs --retained-hub=<digest>` under a 4,096 MB one-job grant and releases the capture hold once the supervisor reaches Cargo. Units that compiled in the previous run should restore from the local unit cache.

Browser acceptance (`browser-acceptance.mjs shell-first`, `shell-index`) follows Hub readiness.

## Second Signed Attempt on f15d0b7be81b

The cut contained both XLSX fixes. Cargo produced 553 artifacts and then failed with E0433 in `semio-plugin-instance-typed-ops`. A committed `[DIAG-UNIT]` heap diagnostic in `🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🏃️mounted-run-and-pump/🦀️.rs` called `semio_framework_trace`, which is only a dev-dependency. It would also have printed to stderr on every publication unit in the shipped Hub. The production path is restored to the plain `with_retained_loan` call.

A whole-Hub `check --keep-going` (`hub-release-check-keepgoing.log`) now runs beside the third signed relaunch, so the remaining broken crates show up in one pass instead of one per signed cycle.

## Third Attempt and Tooling Repairs

- Cut e22ce9d19834 failed before Cargo with `Root command loaders must match the registry (unknown: os,semio,cpp)`. A peer removed those commands from `🎛️commands/🗂️registry/🔣️.json` and deleted the `os` module, but left their loaders in `📜️script.ts`. The three loaders are now removed. `repo ./📜️script.ts --help` lists the commands again.
- The repo pinned-partition race killed two long `repo cargo` checks with "pinned partition holds no complete snapshot/kernel". A worker fixed the snapshot-root key and made inheriting commands hold their own pin. Details are in [repo-pinned-partition-race.md](repo-pinned-partition-race.md).
- Fourth signed relaunch started at 16:19 CET.

- Attempt 4 on cut e0be21d01d94 failed: a peer edit at 16:26 dropped the `micro-commit` and `commit` loaders, which the registry and archivist skills still use. Both loaders are restored, and attempt 5 started at 16:27.

## Repo Cargo Restored and Signed Attempt on 4e266ede10f9

- `repo cargo` failed at every call for a stretch of the afternoon. Commands were running stale sealed implementation snapshots, and several preparation scripts mixed the snapshot root with the original checkout root. The worker promoted the sealed snapshots and moved the Semio conversions, Stdio composition, remodel, graph-manifest and entity-kinds preparation to the original checkout. `check -p semio-hub` now reaches real rustc. The remaining "Prepared member roster changed" failures are live churn across the whole repository inventory, and the built-in retry absorbs them. See [repo-pinned-partition-race.md](repo-pinned-partition-race.md).
- `relaunch-signed-loop.sh` retries the signed launch after tooling failures caused by concurrent edits, and stops on a Rust compile error or after readiness. Attempt 6 on cut 4e266ede10f9 reached 1,731 artifacts after 7,050 s with no compile errors. The supervisor then starts the Hub, the s shell, and the `shell-first`, `shell` and `shell-index` acceptance stages.

## Attempt 6 Compiled Everything and Failed at the Final Link

At about 20:30 CET, cut 4e266ede10f9 had compiled all 1,960 units, 186 of them restored locally, with no Rust errors. Cargo took 12,781 s. The final `os-hub` link failed because Apple `ld` could not parse LLVM 22 bitcode in `libsemio_hub_routes-3419d342b63a9af3.rlib`. The unit cache compiles under a canonical `extra-filename` (`f5b07579e68cf5ee`) and hard-links the outputs to Cargo's name, but the rlib's archive members keep the canonical hash. rustc recognises an rlib's Rust objects by the rlib's own file stem. The renamed bitcode member therefore skipped ThinLTO and went raw to the system linker. A worker is fixing the remapped member names. See [rlib-canonical-member-names.md](rlib-canonical-member-names.md).
- Correction: the member-name theory was wrong. 1,276 of the 1,288 unreadable members carry their own rlib's hash. The real cause is in `🌎️hub/🚀️local-bootstrap/🏃️execution/🟦️.ts:449`, which releases the Hub with `cargo rustc --bin os-hub -- -C lto=off`, a December 5 low-memory workaround. Cargo still plans `lto=thin` and compiles every dependency bitcode-only. The final link without LTO then hands LLVM 22 bitcode to Apple `ld`. The fix moves the Hub's release profile itself to `lto="off"`, so dependencies are compiled to object code.
- 21:40 CET: the profile fix is promoted (`nativeReleaseLtoOffOwners`). The relaunch loop restarted for a full release recompile at lto=off.
- 00:10 CET on December 7: the lto=off run compiled 1,641 units and then stopped on a broken peer refactor in `semio-os-kernel-db-storage-sqlite`. `stages` is now `pub(super)` for its sibling task executor, and the `LeaseGet` view closure no longer converts `LogError` into `DbError`. The crate's focused release check passed. The signed loop and the keep-going check were relaunched.
- 01:05 CET: the signed run on cut 640c3f41a8a4 reached 946 artifacts and failed in `semio-s-artifact-stdio-binary-editor`. The unit cache had kept it local ("this machine carries it"), but the compiler broker refused it (estimated 9,065 MiB against a 9,012 MiB ceiling). A worker is unifying the two decisions. See [carry-ceiling-consistency.md](carry-ceiling-consistency.md).
- ~02:30 CET: the carry decision now uses one forecast predicate. The admit request carries `alone` after a local fallback, and the broker admits such units serially. The scheduler was rebuilt and promoted, and the signed loop relaunched.
- 06:18 and 10:00 CET: both lto=off runs were killed about 4 h in, at 2,017 and 1,987 artifacts, with `ResourceLoanDeadlineExhausted: Original resource loan deadline exhausted`, followed by a Cargo SIGKILL. The release Hub build exceeds the native-child class maximum. A worker is fixing the deadline class and unit sizing. See [release-deadline.md](release-deadline.md). The relaunch loop now reuses the same cut after tooling failures so the unit cache carries over.
- 11:55 CET: the run on cut 356457b0f62a compiled 2,143 units. The warden then killed `semio_hub_vcs` at 10,429 MB, above the 9,830 MB local-unit cap. Release-native uses `codegen-units=1`, and with lto=off each crate now does its full codegen itself. `semio-hub-vcs` gets 8 codegen units through `nativeReleaseCodegenOverrides`; profile tests pass 22 of 22. The loop relaunched on the same cut.
- 12:30 CET: the Hub Cargo pass on reused cut 356457b0f62a completed four times. Each time it restarted because "Input observation anchored at <live>/🧰️framework/Cargo.toml reported a change". The live file has not changed since 07:26, but the cut predates that edit. Preparation observes the original checkout even in a snapshot-only build, which is a regression from the root-split fix. A worker is fixing the root selection.
