# Mixed Merge of Displaced Files Dec 14

Scope: the 110 rows of `skipped.txt` with live-only lines > 0. Per path the newest lost copy was diffed against live. Live copies were backed up before every change under `🗑️generated/mixed-merge-backup/<index>-<sha12 of the old live file>` (hash names keep paths under 256 chars). Every restore re-checked that the live mtime was unchanged since the scan.

Count: (a) restored lost: 94, (b) merged: 9, (b) keep live: 5, (c) leave: 1, no-op: 1.

| # | Decision | Backup | Path | Reason |
|---|---|---|---|---|
| 38 | (a) restored lost | 8e1c14c2278a | `✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🏊️pool/🧪️tests/🔬️unit/🦀️.rs` | lost uses crate::schema::curated_count (exists) in pool_row tests |
| 79 | (a) restored lost | 3505a58e14f4 | `✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧾️domain/📋️clipboard/🦀️.rs` | lost bounds sourcing clipboard items/bytes and returns copy_failed (constants exist) |
| 94 | (b) keep live | - | `✏️s/🔌️plugins/🪵️sourcing/🧩️extensions/🧱️slabs/🧩️component/🔣️.json` | same JSON content (verified equal); live is the canonical sorted-key form matching the descriptor binary |
| 95 | (b) keep live | - | `✏️s/🔌️plugins/🪵️sourcing/🧩️extensions/🪟️windows/🧩️component/🔣️.json` | same JSON content (verified equal); live is the canonical sorted-key form matching the descriptor binary |
| 96 | (b) keep live | - | `✏️s/🔌️plugins/🪵️sourcing/🧩️extensions/🪵️beams/🧩️component/🔣️.json` | same JSON content (verified equal); live is the canonical sorted-key form matching the descriptor binary |
| 108 | (a) restored lost | a66ecc1d3cb3 | `✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🔌️catalog-out/🔣️.json` | lost fixture is expanded and carries the indexedJoin block |
| 2 | (a) restored lost | 8135fb2b5ba1 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/🧾️frame-build/🧮️frame-transaction/🦀️.rs` | lost passes &state.session to enqueue_world3d_event, matching the live signature |
| 3 | (a) restored lost | 97dcdc1543f6 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⚙️EngineCanvas/🧪️tests/🧩️wgpu-engine-surfaces/🚪️engine-close-and-world3d-fixtures/🦀️.rs` | lost passes &state.session to enqueue_world3d_event, matching the live signature |
| 4 | (a) restored lost | 7223f5c1b6f7 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🗃️scene-state/🦀️.rs` | lost adds TableReadOnlyAccessibilityNode/TableReadOnlySelection imports (read-only table accessibility) |
| 5 | (a) restored lost | 60d98996621e | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🍱️view-chrome/🎨️theme-file-import-and-accessibility/🦀️.rs` | lost adds playground navbar role toggles to the pointer-capture exemption |
| 6 | (a) restored lost | e0199016aae9 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📂️doc-open/🎨️theme-file-import-and-accessibility/🌐️open.rs` | lost makes read_picked_range pub(super), as its restored callers need |
| 7 | (a) restored lost | ae6419690778 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📂️doc-open/🎨️theme-file-import-and-accessibility/📂️open.rs` | lost makes read_selected_file pub(super), as its restored callers need |
| 25 | (a) restored lost | 1a1a02933c49 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/🟦️.ts` | lost destructures the host-document effect functions that createTurnDrivers already returns |
| 26 | (a) restored lost | 6272f47c0cdb | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🖱️scene-interaction/🦀️.rs` | lost uses focus_table_stepper_pointer (defined in restored text-and-table-focus) |
| 33 | (a) restored lost | 6ac9f6844abe | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🏗️compiler/🌐️wasm/📋️plan/🟦️.ts` | lost gates the wasm optimizer by profile via wasmRendererOptimizerV1 |
| 39 | (a) restored lost | 1785e7b1a197 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🧩️retained-ui-engine/🦀️.rs` | lost imports the keyboard-grid and read-only accessibility functions of the restored focus/dump modules |
| 48 | (a) restored lost | acba48c4f529 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📂️doc-open/🔖️identity-and-types/🦀️.rs` | lost adds archive export owner/answers to doc-open identity types |
| 49 | (a) restored lost | 26ca790fa186 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🪟️window-panes/📋️clipboard-activation/🟦️.ts` | lost splits queueSystemClipboardText out |
| 51 | (a) restored lost | 60d8f70058ef | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🪀️view-panels/🎨️theme-file-import-and-accessibility/🦀️.rs` | lost adds keyboard_grid: false to the chrome literals (field exists in live accessibility contract) |
| 55 | (a) restored lost | 359d8a8401ad | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/📦️kernel-runtime/🏊️kernel-pool/🚀️turn-dispatch-and-pool-runner/🦀️.rs` | lost excludes owner-ack pages from auto-ack |
| 57 | (a) restored lost | dc84d996384c | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/🖼️render-and-turn-drivers/🧪️tests/🟦️.ts` | lost test matches the host-effect handoff chain (retireHostDocumentEffects etc.) |
| 61 | (a) restored lost | c855df4a5e04 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️server/🎚️config/🟦️.ts` | lost adds managed WGPU renderer receipt (createWgpuRendererReceiptV1 exists) |
| 62 | (a) restored lost | 3b4491f47c25 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/🔌️plugin-handle/🟦️.ts` | lost adds host document effect functions to plugin handle |
| 64 | (a) restored lost | 6428d1b83a98 | `🧰️framework/🔨️modules/🖱️ui/🧱️elements/📊️Table/🟦️.tsx` | lost adds immutableAccessor memoised cells to Table |
| 65 | (a) restored lost | 1b2b4aa47419 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🧾️typed-operations-and-handle/🟦️.ts` | lost adds host document effect/progress operations to the handle type |
| 80 | (a) restored lost | a31676de40d0 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🍱️view-chrome/🖼️chrome-frame-and-main-window/🦀️.rs` | lost adds spawned-document navigation chips and widens visibility |
| 85 | (a) restored lost | cb03af61b86d | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️server/🧪️tests/🟦️.test.ts` | lost adds Sourcing renderer-root and receipt tests |
| 88 | (a) restored lost | 9e7a4419ca66 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧰️native-extension-store/🦀️.rs` | lost dedupes identical installs and validates ownership |
| 89 | (a) restored lost | 7d9360f33497 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📡️kernel-protocol/📥️lifted/📬️kernel-replay-client/📄️typed-result/🦀️.rs` | lost adds requires_owner_ack and host cancel token helpers |
| 99 | (a) restored lost | 7d9201f3a91f | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🧩️component/🟦️.tsx` | lost adds keyboard grid tests |
| 102 | (a) restored lost | 9cec1f428c08 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🚰️frame-pumps/🧭️pumps/🦀️.rs` | lost adds archive export owner handling |
| 103 | (a) restored lost | 123ea6f5079d | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🧪️wgpu-local-folders/🦀️.rs` | lost tests host cancel adoption (adopt_host_cancel chain) |
| 104 | (a) restored lost | 79e653025ef6 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/🛎️frame-actions/🎮️interaction-state/🦀️.rs` | lost binds stepper IME text streams to the stepper epoch |
| 106 | (a) restored lost | a0a3cf3051f9 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🧮️table-and-paint2d/🦀️.rs` | lost adds stepper value editing |
| 107 | (a) restored lost | 8b4e206e2d1e | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🫧️surfaces/🧬️component/🦀️.rs` | lost adds pending cancel acks, progress and host cancel tokens |
| 109 | (a) restored lost | 4f22a84dbfcc | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/✍️text-and-table-focus/🦀️.rs` | lost adds draft base/epoch and finish_focused_table_stepper |
| 110 | (a) restored lost | 0911f1263a24 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🪝️window-actions/⚙️settings-and-dock-persistence/🦀️.rs` | lost adds host document cancellation adoption |
| 12 | (a) restored lost | 26150b44b874 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📜️script.ts` | lost passes root to holdHostV1 (root-scoped host identity) |
| 19 | (a) restored lost | 79ae709ed5c7 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧬️schema/🔣️.json` | lost adds snapshots to the jobserver schema enum |
| 24 | (a) restored lost | b99449d57b7f | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🟦️.ts` | lost passes the quarantine directory as home to quarantineStrandedNativeRootEntriesV1, whose live signature requires it |
| 28 | (a) restored lost | 8e503ca53a51 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/📥️inputs/🏭️producers/🟦️.ts` | lost wraps the producer run in withHandledScriptInvocationSignalV1 (exists) |
| 29 | (a) restored lost | 4892747ce059 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/🟦️.ts` | lost forwards sha256For through projectArtifactConfig |
| 30 | (a) restored lost | dbcf84f3827e | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔏️key/🧪️tests/🧠️memo/🟦️.ts` | lost asserts the toolchain content line (richer test) |
| 43 | (a) restored lost | 8d47eee630c4 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🧪️tests/🛣️lane-root/🟦️.ts` | lost tests the machine-state shared prefixes and partitions |
| 53 | (a) restored lost | 78b6b47a247e | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/🟦️.ts` | lost threads AbortSignal and unit.target through the fleet cache |
| 67 | (b) merged | c36fa841c3f0 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts` | live has persistent-state release function; lost adds disjoint persistent quota checks: took lost hunks except live release block and casts |
| 68 | (b) merged | 52e11ac05d10 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📜️journal/🟦️.ts` | live has persistent-state-released event; lost adds maximumPersistentBytes policy and requireNativeStorageDisjointQuotaV1 (imported by restored tests): took lost type/function hunk only |
| 71 | (a) restored lost | 75f5bcb0873d | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧪️tests/warden-retry.test.ts` | lost adds multi-pass Warden diagnostic test |
| 75 | (a) restored lost | 874bebc24aaf | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧭️remap/🟦️.ts` | lost keeps inodes/temporary state for equal link names |
| 77 | (a) restored lost | 2c9b2b060d29 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/📥️inputs/📸️capture/🟦️.ts` | lost adds sha256For to the vite capture |
| 87 | (a) restored lost | 8cd55d4e3c09 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧭️remap/🧪️tests/🔗️link-names/🟦️.ts` | lost adds inode-keeping link-name tests |
| 92 | (a) restored lost | 8a5938eea011 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧭️remap/🔍️embedding/🟦️.ts` | lost counts embedded path values through invoked macros |
| 93 | (a) restored lost | 185a4b31873c | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧪️tests/🟦️.ts` | lost adds announced-output late-landing tests |
| 100 | (a) restored lost | f5e2fcf8f2ac | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧭️remap/🔍️embedding/🧪️tests/🔣️.json` | lost adds macro cases |
| 101 | (a) restored lost | b48e73a1aa97 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🧪️tests/🐍️oracle/🐍️.py` | lost adds reuse-floor and signature oracle |
| 1 | (a) restored lost | 3f443c9d303e | `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🧪️tests/🔬️views-value-round-trip/🦀️.rs` | lost adds TableScene.read_only_accessibility to the test literal; matches the restored struct |
| 8 | (a) restored lost | 906f28d97613 | `🧰️framework/🛍️products/💻️os/🔨️modules/🔁️workflow/🗿️artifacts/🏃️run/🚪️io/🪶️sqlite/📸️snapshot/💰️backing/🔍️rows/🦀️.rs` | lost reads 11 columns for input fingerprints (InputEdgeFingerprint edge identity) |
| 9 | (a) restored lost | 2929587e16a4 | `🧰️framework/🛍️products/💻️os/🔨️modules/🔁️workflow/🗿️artifacts/🏃️run/🧪️tests/🏃️run/🦀️.rs` | lost builds InputEdgeFingerprint in the test (run snapshot edge identity) |
| 10 | (a) restored lost | 76687e811541 | `🧰️framework/🛍️products/💻️os/🔨️modules/🔁️workflow/🗿️artifacts/🏃️run/🧪️tests/🔬️receiving/🦀️.rs` | lost builds InputEdgeFingerprint in the test (run snapshot edge identity) |
| 11 | (a) restored lost | ca3ea5eb3f63 | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🏁️completion/🧪️tests/completion-group.json` | lost adds emitter-pin/null-pin completion mutation cases |
| 13 | (a) restored lost | f4861de83fa4 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🔗️dependencies/🧪️tests/🔣️vite.json` | lost adds .vite-temp cases to the generated-name fixture |
| 14 | (a) restored lost | f5247bb462d2 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🏃️invocation/🟦️.ts` | lost passes process.env and root to withBuildCapacityV1 |
| 15 | (a) restored lost | d279a885742b | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/⌨️command/🟦️.ts` | lost adds maximumRequeues to the scheduler config wire |
| 16 | (a) restored lost | 6ffad4c051ec | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🗓️scheduler/🟦️.ts` | lost adds maximumRequeues to the scheduler config wire |
| 17 | (a) restored lost | 1285300283e8 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/⌨️command/🌐️host/🔭️status/🟨️.mjs` | lost passes root to requestHostStatusV1 |
| 18 | (a) restored lost | c772cddb6416 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧫️private-repository/📥️invocation/🟦️.ts` | lost rewrites the scratch-parent docstring to the lane-volume rule |
| 20 | (a) restored lost | 1fccf5dcb061 | `🧰️framework/🛍️products/💻️os/🔨️modules/🔁️workflow/🗿️artifacts/🏃️run/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts` | lost builds structural input-edge fingerprints in the test generator |
| 21 | (a) restored lost | d16a9182dfb7 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🌱️birth/🟦️.ts` | lost adds rootDevWorkflowFreshCapabilitiesV1 (exists in dev/birth) |
| 22 | (a) restored lost | 8e9982c44d16 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/🧾️declarations/🦀️.rs` | lost trims leading blanks before the export keyword (untyped path) |
| 23 | (a) restored lost | cb732a972caa | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧰️tool-setup/📋️report/🧬️schema/🔣️.json` | lost adds readOnly rustup probes and probeTimeoutMilliseconds, used by tool-setup report |
| 27 | (a) restored lost | da430b855f7d | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🛂️descriptor-verification/🟦️.ts` | lost uses type-only imports |
| 31 | (a) restored lost | fe43003db1bb | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧪️tests/📈️unit-growth/🟦️.ts` | lost asserts the authentication refusal text |
| 32 | (b) keep live | - | `🧰️framework/🔨️modules/🎭️actor/🧪️tests/🗞️typed-operation-page/🧫️fixtures/🔣️.json` | live fixture adds commitWitness lane 17 and renumbers hostCancel to 18; lost lacks commitWitness; lost-only lines are the older numbering |
| 34 | (a) restored lost | ad993dc7cbde | `🧰️framework/🛍️products/💻️os/🔨️modules/🔁️workflow/🗿️artifacts/🏃️run/🧬️schema/📸️snapshot/🟦️.ts` | lost adds InputEdgeFingerprint to the snapshot type |
| 35 | (c) leave | - | `Cargo.lock` | lock file is regenerated by cargo; live carries new crates (pixels-vp8l, replica-engine-base/gate, segmented-download-contract) that lost predates; only 3 lost lines (replica boundary/git/lock deps) |
| 36 | (a) restored lost | 09a493494e14 | `🧰️framework/🛍️products/💻️os/🔨️modules/🔁️workflow/🗿️artifacts/🏃️run/🚪️io/🪶️sqlite/📸️snapshot/📏️value/🦀️.rs` | lost hashes the seven input-edge fields |
| 37 | (a) restored lost | d310d3544a20 | `🧰️framework/🛍️products/💻️os/🔨️modules/🔁️workflow/🗿️artifacts/🏃️run/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs` | lost writes the input-edge columns to run_port_fingerprint |
| 40 | (a) restored lost | 00073f9cf77f | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/⌨️command/🌐️host/🟨️.mjs` | lost passes root to the host endpoint calls |
| 41 | (b) merged | 81f492bba825 | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/🌍️world3d/🦀️.rs` | live has newer hovered_ids doc/guard, lost adds keyboardSelection grid: merged both |
| 42 | (b) merged | d868fbaa8a25 | `🧰️framework/🔨️modules/🏃️process/💾️state/🟦️.ts` | live has handoff/custody-proof work; lost adds maximumPersistentBytes accounting: took lost lines 59 and 61 onto live |
| 44 | (a) restored lost | 13e3dbc26b1e | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🏁️completion/🧪️tests/completion-group.test.ts` | lost adds emitter-pin tests and shared emitter pin requirement |
| 45 | (a) restored lost | a59a413c441c | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🔎️owner-discovery/🏭️farm/🧪️tests/🐘️heavy-child/👷️fixture.ts` | lost drops the unused workspace-store stub (live consumers import it from workspace-store) and adds inputs |
| 46 | (b) merged | 419ccd82562a | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs` | live has context.pause test hook; lost resolves the statfs import without an installed-only literal path: took lost import line only |
| 47 | no-op (identical) | - | `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/📄️views/🦀️.rs` | live already identical to lost (changed after the scan window) |
| 50 | (a) restored lost | 598df388213d | `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🎮️command-framework/🦀️.rs` | lost adds OwnedChild transport to the command framework |
| 52 | (a) restored lost | 95de92c5fb0e | `🧰️framework/🛍️products/💻️os/🔨️modules/🔁️workflow/🗿️artifacts/🏃️run/🚪️io/🪶️sqlite/📸️snapshot/🟦️.ts` | lost reads 11 columns with input-edge fields |
| 54 | (a) restored lost | 65d20493d3fc | `🧰️framework/🛍️products/💻️os/🔨️modules/🔁️workflow/🗿️artifacts/🏃️run/🧪️tests/🧫️fixtures/🧬️mutations/✅️finish-run-node/🧾️wire-witness/🦠️mutation/🔣️.json` | lost mutation fixture uses the edge-identity fields |
| 56 | (a) restored lost | a6ebc8efa79e | `🧰️framework/🛍️products/💻️os/🔨️modules/🔁️workflow/🗿️artifacts/🏃️run/🚪️io/🪶️sqlite/📸️snapshot/💰️backing/🦀️.rs` | lost decodes InputEdgeFingerprint rows |
| 58 | (a) restored lost | 1d861806893e | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🧪️tests/🟦️.ts` | lost adds componentSnapshotLockScopeV1 and snapshotStepOwnerV1 ports |
| 59 | (b) merged | 50bd7abf9bff | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📖️texts/🔣️.json` | lost adds retained-sourcing-reused text and notice detail; its rename of exact-generation3d key not taken because playground.ts still uses the generation3d key |
| 60 | (a) restored lost | 17c351540812 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🧪️tests/🧭️sites/🟦️.ts` | lost adds store/linked node_modules fixtures |
| 63 | (a) restored lost | a89e2c2a59ed | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/🧾️declarations/🟦️.ts` | lost allows leading whitespace before export in the declaration scan |
| 66 | (b) merged | 79c94ac343cf | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/⚙️engine/🦀️.rs` | live has phantom-delete guard in the walk; lost adds written_after_head (live follow code already calls it) and marker epoch: took lost hunks except the delete branch |
| 69 | (a) restored lost | b8b5ba2bda91 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📥️execution/🟦️.ts` | lost verifies the graph closure for run in snapshot lanes |
| 70 | (a) restored lost | d23787072702 | `🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🔖️turn-result/🧪️tests/🟦️.ts` | lost adds unsigned wake tests |
| 72 | (a) restored lost | aef19682d9ae | `🧰️framework/🔨️modules/🎭️actor/🧪️tests/🗞️typed-operation-page/🟦️.ts` | lost imports fixtures and adds the owner-ack page test |
| 73 | (a) restored lost | d8fd200270dc | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧰️tool-setup/📋️report/🦀️.rs` | lost adds read-only rustup verification |
| 74 | (a) restored lost | d11cfa826a11 | `🧰️framework/🛍️products/💻️os/🔨️modules/🔁️workflow/🗿️artifacts/🏃️run/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json` | lost fixture carries input-edge identity |
| 76 | (a) restored lost | 13b417bddddb | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🏛️service/🟦️.ts` | lost adds boot progress logging test hooks |
| 78 | (a) restored lost | 2d4dd5e7d43e | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🧪️tests/🟦️.ts` | lost replaces busy-loop with timed beats and adds time budgets plus import-resolution test; live-only lines are the older form of the same hunks |
| 81 | (a) restored lost | 6533e01fc168 | `🧰️framework/🛍️products/💻️os/🔨️modules/🔁️workflow/🗿️artifacts/🏃️run/🧬️schema/📸️snapshot/🦀️.rs` | lost adds InputEdgeFingerprint |
| 82 | (b) merged | 0016e9f6f77f | `🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts` | live has commit-witness lane 17/hostCancel 18; lost adds WireTurnWakeV1 and owner-ack exclusion: merged on live constants |
| 83 | (a) restored lost | 3a0f50f9a3a5 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/🏃️local/🧪️tests/🟦️.ts` | lost adds the loan-budget test |
| 84 | (a) restored lost | 1e8b2f602a3b | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏛️service/🟨️.mjs` | lost splits boot with step names and progress heartbeat |
| 86 | (b) merged | 8741f877da26 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/⚙️engine/🧪️tests/🦀️.rs` | live has phantom-delete test; lost adds retired-origin newer-local test (fixture exists): appended lost test to live |
| 90 | (a) restored lost | 2f81c1e2cef8 | `🧰️framework/🛍️products/💻️os/🔨️modules/🔁️workflow/🗿️artifacts/🏃️run/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/📏️semantic-cells/🔣️.json` | lost updates fixture byte counts for the wider fingerprint rows |
| 91 | (b) keep live | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🏃️daemon/🧪️tests/📡️.rs` | live is the newer refactor onto shared helpers (start_walking, after_turns, until, Running exist in the tests module); lost inline helpers are the older form |
| 97 | (a) restored lost | 8bf3600af05b | `🧰️framework/🛍️products/💻️os/🔨️modules/🔁️workflow/🗿️artifacts/🏃️run/🧬️schema/📸️snapshot/🔣️.json` | lost schema defines inputEdgeFingerprint |
| 98 | (a) restored lost | 47532fd69b7f | `🧰️framework/🛍️products/💻️os/🔨️modules/🔁️workflow/🗿️artifacts/🏃️run/🧬️schema/🧬️mutations/✅️finish-run-node/🧬️schema/🔣️.json` | lost schema defines InputEdgeFingerprint |
| 105 | (a) restored lost | b68d61a0354b | `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🚦️verbs/🧼️workspace-verbs/🦀️.rs` | lost adds owned cleanup tools via OwnedChild |

## Cargo.lock
Left unchanged. Live carries 163 lines for crates that landed after the lost copy (`semio-framework-pixels-vp8l`, `-replica-engine-base`, `-replica-engine-gate`, `-segmented-download-contract`); the 3 lost-only lines are older replica dependency edges (`-replica-boundary`, `-replica-git`, `-replica-lock`) that the live replica split no longer lists. The lock is regenerated by cargo from the manifests, so restoring a stale copy would only make the next build rewrite it.

## Dependency gaps outside the 110 rows (not touched)
Restored tests/code reference symbols that only exist in lost copies of files that are not in `skipped.txt`:
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/🏃️local/🟦️.ts` (needs `typecheckLoanMillisecondsV1`, `typecheckCompileTimeoutV1`, `typecheckPreparationLeftV1` for row 83): lost hlc 1796956056450, 25 lost-only / 14 live-only lines.
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧯️warden-retry/🟦️.ts` (needs `componentPassWardenDiagnosticV1` for row 71): lost hlc 1796967728313, 4 lost-only / 0 live-only lines (strict superset, safe to restore).
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🌉️program-bridge-entry/🦀️.rs` (defines `HostDocumentEffectToken`, `HostDocumentCancellation`, used by rows 103, 107, 110): lost hlc 1797048316235 (m13), 161 lost-only / 12 live-only lines.

No build or test was run (a sourcing launch is compiling). Verification done: JSON validity of row 59, semantic equality of rows 94-96, symbol cross-checks for the lost-introduced identifiers.

## Follow-up: gap files and dependency scan (Dec 14)

Backups: `🗑️generated/mixed-merge-backup/` as `A01-A03` (typecheck), `B01-B06` (program bridge) and `G00-G15` (scan). Method: for each touched file, tokens (8+ chars) that no untouched file defines were mapped to the newest lost copies of the files that define them. Each such lost file was diffed against live and restored (live-only lines are only the older form) or hunk-merged (live has newer independent edits). No cargo or bun build was run.

### Requested gap 1: typecheck local loan

| File | Decision | Reason |
| --- | --- | --- |
| `build/🔬️typecheck/🏃️local/🟦️.ts` (A01) | merged | Lost hunks at live lines 27, 43, 49, 53, 112, 118, 135, 147 added `typecheckLoanMillisecondsV1`, `typecheckCompileTimeoutV1`, `typecheckPreparationLeftV1`, the `prepare` wrapper with `spent` and the compile-timeout call. Live's newer `typecheckResolveDeclarationsV1` flow stays. |
| `build/🔬️typecheck/🔣️.json` (A02), `🧬️schema/🔣️.json` (A03) | restored | Single-line rename `workflowBudgetMs` to `preparationBudgetMs`, which the merged code reads. |

Stale, not touched: `typecheck/🏃️local/🧪️tests/loan.test.ts` and `loan.json` still say `workflowBudgetMs`. They need the same rename by whoever owns that test.

### Requested gap 2: program bridge host documents

Live had already split the exchange into the crate `semio-renderer-wgpu-program-exchange` (lost had it as a child module and defined the host types in the entry file). The lost chain was therefore merged onto live's crate layout, not copied:

| File | Decision | Reason |
| --- | --- | --- |
| `ProgramBridge/🎯️targets/🧊️wgpu/🧳️wasm-program-exchange/🦀️.rs` (B03) | merged | Added `HostDocumentExchange`, `HostDocumentOutcomeExchange`, `HostDocumentCancellation`, `ProgramHostAction`, `HostDocumentEffectToken` alias and the `HostProgress`/`HostReceipt` re-exports at the crate root. Took lost hunks `handle_action` returning `ProgramHostAction`, `host_cancellations`, `notify_host_document_progress`, `acknowledge_host_document_cancel`, `terminal_page_ack`, `acknowledge_host_document_outcome` and the reentrant-cancel test. Kept live's crate header, `pub` visibility and `ProgramEphemeralSnapshot`. |
| `.../🧳️wasm-program-exchange/📦️packages/🦀️rust/Cargo.toml` (B04) | edited | Added `semio-framework-actor`. `Cargo.lock` (B06) got the same edge in `semio-renderer-wgpu-program-exchange`. |
| `ProgramBridge/🎯️targets/🧊️wgpu/🦀️.rs` (B02) | merged | Re-exports the host types from the exchange crate. Kept live's crate use, `original-media` modules and test modules. Not taken: lost's child-module layout and `media-transfer` swap, which are older than live's crate split. |
| `.../🌉️program-bridge-entry/🦀️.rs` (B01) | restored from lost, minus its struct definitions | Lost is a superset (live-only lines were the older `handle_action`/`load_operation_document_pack`). The four host structs now live in the exchange crate. Adds `decode_attributed_document_origin` and its fixture test. |
| `🪢️program-bridge/📦️packages/🦀️rust/Cargo.toml` (B05) | edited | `semio-framework-actor` moved from dev-dependencies to dependencies (the entry's public signatures use it). |

### Scan results for the other clusters

Restored from lost (live-only lines were the older form): `deferred-menus`, `incremental` (progress budget), `commands/registry` source, test json and test ts, `dependency-bootstrap` test, `sqlite snapshot` test, `component-pass storage-gate` test (G00, G04, G05, G08-G11, G15).
Merged: `native-build/🟦️.ts` (G07, only the ordinary-descriptor-lane hunk; live's `nativeStatfsSyncV1` and recovery imports kept), resident `host/🟨️.mjs` (G12, boot-phase heartbeat and `POLICY_V1`; live's disk-relief, worker-state and descriptor stamping kept), resident `plan/🟨️.mjs` (G13, boot heartbeat and `cpuAdvanceMilliseconds`; live's `liveServicesV1` and fallback kept), resident `schema/🔣️.json` (G14, `HostBootPhase`, `bootCpuAdvanceMilliseconds`, `bootProgressMilliseconds`; live's `SliceWorkerStatus`, worker policy and messages kept; JSON parses).
Kept live: `typed-operations/🦀️.rs` (same functions, only reordered and redocumented).
Identical in lines to lost, nothing to do: all other files in the scan (fleet-fetch install, unit-cache uploader, broker, operation-progress, table, shell staging and the rest); the earlier orphan hits there were scan noise from touched-file masking.

Open points: the resident plan merge keeps live's `liveServicesV1` fallback while lost's candidate-based log reading (`candidates`, `read`) was not adopted wholesale; if the start-wait test fails, compare with the lost `plan/🟨️.mjs`. Nothing was built or run, so all of this is unverified beyond JSON parsing and symbol checks.
