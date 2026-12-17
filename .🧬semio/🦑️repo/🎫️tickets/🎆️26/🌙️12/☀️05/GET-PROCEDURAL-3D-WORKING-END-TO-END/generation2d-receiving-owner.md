# Generation2D Receiving Owner

The previous receiving-owner audit identified eighteen mutation derives targeting the JSON pack crate instead of the native owned value decoder. The eighteen declarations now target `semio_framework_value_native_owned`, and the five mutation package manifests declare that dependency.

The artifact test was blocked waiting for the repository graph service and was cancelled. A focused composition example export test was started with `repo test-file`; its result remains pending. End-to-end behavior and browser journeys have not been verified. No workspace lockfile was changed.

All five new dependency paths were resolved against their Cargo manifests using Python tomllib. The focused test remains in snapshot capture; no test verdict is available.

Lock parity: added the owner dependency to each of five Generation2D mutation package entries in the generation2d, procedural bridge, development composition, fixture sweep, and hub lockfiles. TOML parsing verified all 25 entries. The s workspace lockfile contained none of these packages. The prior focused test was cancelled after snapshot fallback; a new snapshot-disabled run is checking the managed Rust tools.

The staged Generation2D browser refused opening the main window because its WindowConfigOwner inherited the unsupported disposer birth default. Current source confirmed the same omission in all three editor window owners. Each now uses the canonical bounded disposer birth and has a Rust regression law asserting birth succeeds. A rebuilt browser and native tests are needed to verify. The focused test-file route refused nested Cargo through the TypeScript door; direct native export and locked mutation checks are queued on host capacity.

Direct locked mutation check reached Rust and failed in unrelated `semio-os-kernel-neural-engine-model`: `incoming_signatures` in `🔏️hash-and-dirty-set/🦀️.rs:84` has ambiguous returned borrowed key lifetime (E0106). The Generation2D crate was not reached. The direct export test remains queued for memory.

After the shared neural lifetime fix, the direct `--locked` Generation2D mutation library check passed (exit 0; existing warnings). Direct tests for the three disposer birth laws are pending.

Direct locked native disposer birth regression passed for all three owners: edit mode 2 tests and generate mode 1 test. The export request was cancelled while queued to sequence resource usage; its rerun awaits available headroom.

Browser restart trace: after No example then Demo, Flow rejected ticks while its preview cancellation cursor was still live. The 2D job previously started cancellation on close but did not advance it; the 3D job contains a retained-effect drain. The 2D job now drains both document and generation sessions during close and before dispatch, lifts completed cancellation, and re-owes affected windows. A neutral cancellation gate fixture, independent TypeScript fixture model, real-session gate law, and mounted abort/restart lifecycle extension were added. Explicit Bun oracle passes; `repo test-file` incorrectly reported success with zero tests. Native preview-eval compile and export test are still in progress; the mounted restart law and rebuilt browser have not yet run.

Direct dev-composition export test failed before executing tests: 3D preview-eval response-wire imports three undeclared crates (`semio_plugin_decl_app`, `semio_plugin_command`, `semio_plugin_job`), E0433. Native 2D preview-eval check passed. The focused mounted editor restart test was started with 20.53 GiB free; verdict pending.

The focused mounted restart test was admitted, but failed before assertions when the managed Rust image ran out of space writing the incremental dep graph (ENOSPC); exit 101 after managed reclaim/retry. Host free space afterward was 19.38 GiB, so that is not evidence that the Rust image has headroom. The implementation and tests still require a mounted restart verdict.

Rerun with `CARGO_INCREMENTAL=0` reached the 2D editor-routes integration test compilation, but failed with 53 test-harness errors before tests ran. The errors include duplicate imports, stale `pending_effects` and archive APIs, missing fixture imports, and outdated `ActionMeta` types. The new restart assertion also calls the currently stale fixture helper, so the mounted result is unverified. Rust image remained above 13 GiB free before this failure.

## Mounted restart harness investigation

The existing `editor-routes` test target fails compilation with 53 stale harness errors, separate from the preview change. A temporary focused target using the registered real app compiled and ran; feeding all setup operation effects back to the host allowed its initial preview run to start and finalize. On the subsequent admitted `AddWidget` path it panicked with `ordered-map root must be explicitly retired before drop: OrderedMap<WidgetLayout> len=1`. The captured run did not include a backtrace, so it does not establish whether the unretired map was fixture data or inside the admitted production turn. The temporary failing target was removed. The shared fixture now handles current API signatures and distinguishes a pending poll from an empty completed poll. The cancellation gate fixture and production cancellation drain remain; a mounted cancellation/restart verdict is still outstanding.

The cancellation-gate law was moved from the stale editor-routes suite into the preview-eval library test module, using the same language-agnostic fixture and real session retirement. The locked native library test passed: 1 passed, 0 failed, 0 filtered, with one worker and incremental compilation disabled.

## Tool-run step identity

The panel collision reproduced in both English and German after the example was reopened. Native run presentation steps and framework lifecycle steps each allocate sequences independently starting at 1; `ToolRunEntry::progress` previously appended both rings unchanged and the panel used only the sequence for a sibling key. The progress merge now resequences the framework portion, and the panel keys the original rows by generation, source and sequence so keys for existing entries remain stable when either source grows or older entries are evicted. Ring coalescing intentionally updates the surviving row sequence, so coalescing changes its key. The language-agnostic fixture covers overlapping sequences and ring advancement; an independent Bun test passed one test with seven assertions. The locked native library tests passed: 2 passed, 0 failed, 20 filtered; the separate merge and key Bun oracles also passed. Browser verification requires a rebuilt component.

The previous editor-routes compile log had 16 missing fixture-context references, a duplicate import and stale fixture type; these clear common harness errors were corrected. The same log also showed distinct window-config source/admission and archive admission API drift, private owner access and stale command payloads. A fresh editor-routes compile was cancelled after it began, to prioritize the targeted addressed-dispatch regression; remaining current errors are unverified.

## Addressed graph slider ingress

The reactor original action custody injects `windowId` from the addressed window before dispatching to the app. The closed `nodeGraphEdit` root schema rejected that standard field, even though the React slider supplied a valid `operations`, `gesture`, `commit`, and `surfaceId` payload. The shared schema and decoder now accept one non-empty `windowId` as advisory, while routing authority remains the addressed context. The language-agnostic fixture includes a 2D Width=31 commit and invalid IDs; the independent AJV oracle passed 3 tests and 59 assertions. Refusals now report a bounded list of unknown field names and operations count without values; the diagnostic oracle passed. Native companion regression is queued; browser revalidation requires a fresh component.

## Replica reconciliation

The later shared-tree update removed the addressed graph root fields, all three window disposer births, the preview cancellation gate and drain, tool-run stable row identities and numeric merge, seven mutation derive targets and five mutation manifest dependencies. These were overlaid on reread live files; the unchanged diagnostic and fixture files were reused. The cancellation drain was reconstructed against the current session API and must be compiled and retested; the earlier passing native result applied to the pre-reconciliation source. The root agent reconciled all 25 lock entries. AJV independently accepted all four allowed addressed/surface cases and rejected all five malformed cases against the restored schema. File-level fixture checks verified three step-key rows, three merge rows and both cancellation targets. Native and browser revalidation remain outstanding because the repo launcher is unavailable and the component must be rebuilt.

Reconciled files:

- `🧰️framework/🔨️modules/🛠️tool-machine/🕸️node-graph-edit/🦀️.rs`
- `🧰️framework/🔨️modules/🛠️tool-machine/🧬️schema/🔣️node-graph-edit-rows/🔣️.json`
- `🧰️framework/🔨️modules/🛠️tool-machine/🧪️tests/🧪️node-graph-edit-rows/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⏯️tool-run/🔁️refold-finalize-and-entry/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⏯️tool-run/🪧️panel-groups/🦀️.rs`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/⏯️tool-run/🦀️.rs`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/🦀️.rs`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/⏯️preview-eval-run.json`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/🧪️tests/🔬️unit/🟦️.ts`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️app-fixture/🦀️.rs`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️node-graph-edit/🧪️tests/🔬️unit/🦀️.rs`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🎛️command-surface-laws/🦀️.rs`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/📜️manifest-and-cross-cutting-laws/🦀️.rs`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🎲️generations/📦️packages/🦀️rust/Cargo.toml`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📄️document/📦️packages/🦀️rust/Cargo.toml`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/Cargo.toml`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧩️widgets/📦️packages/🦀️rust/Cargo.toml`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🪢️synapses/📦️packages/🦀️rust/Cargo.toml`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔗️connect-synapse/🦀️.rs`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔢️change/🦀️.rs`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔤️change-schema/🦀️.rs`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🗑️delete-widget/🦀️.rs`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🚚️move-nodes/🦀️.rs`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧹clear-widget-layout/🦀️.rs`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🦀️.rs`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/🎚️config/🦀️.rs`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🕸️flow/🎚️config/🦀️.rs`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/🧬️generate/🪟️windows/👁️preview/🎚️config/🦀️.rs`
