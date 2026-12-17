# Process Runtime Findings

The Process 3D artifact declares the editor document codec, schema, inference, and composers. Replay is implemented in `🧬️schema/💡️inferences/🌳tree/🧮️evaluation/🦀️.rs`, which evaluates stock, cuts, drills, and attachments through the B-Rep kernel and publishes tessellated pieces to the workpiece surface.

The existing tree case suite reads language-neutral JSON cases and refers to an independent mesh boolean oracle. The workpiece suite covers the rendered stock, replay cursor, selection, placement and exports.

The workpiece inline selection test used an obsolete three-argument call after the derivation-tree change; it now uses the current shown-piece list contract. Test execution was blocked before compilation by missing exports in the repository launcher, first `hostAvailableOrFreeBytesV1`, then `openRepositoryProductsLayoutV1`.

The repository Cargo preflight also found an unused dependency on a nonexistent `semio-os-store-one-item-operation-wire` crate. The publication crate already mounts the operation-wire source directly, no Rust source refers to the missing crate, and the lockfile has no entry. Removed that dependency; Cargo proceeded past preflight and generated source setup into compilation.

The first Cargo build reached the DSL text emitter and failed because four module declarations referenced nonexistent files. The borrowed encoder already contains the methods and does not reference those modules. Removed the dangling declarations and restarted the warm build. The separate tree-case test-file route reached its source snapshot and failed before tests on missing `OFFLOAD_REASONS_V1` in the repository launcher.

The warm retry successfully compiled `semio-framework-dsl-record-emission` after removing those declarations; the inference build continues through downstream dependencies.

The warm build then reached snapshot-clone and found a public re-export of three removed seal metric symbols. The store defines none of them and Process has no consumers; removed the stale re-export and restarted the test.

Workpiece hover formerly considered only indices zero through seven when resolving a step to a visible output. The lookup now selects the lowest visible output index whose parsed producer equals the step id. `workpiece-hover.json` checks outputs 9 and 12 and a different producer sharing the prefix; the test recomputes the expected answer from the case independently. Framework and Process Rust-source scans found no consumers of the removed store metric exports.

The warm retry has waited beyond the 300-second capacity threshold while the dependency-ensure and dev-server processes hold the machine budget. The regression is not yet verified by a native test run.

The warm retry compiled snapshot-clone and reached store replay, where three calls used obsolete `HistoryFoldJob` signatures. Updated `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔁️replay/🧬️supersession/🦀️.rs` to the current one- and two-argument methods and restarted the test.

The next compiler blocker was the missing gated `FixtureLifetime` re-export in `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🎚️config/🧭️owner-registry/🦀️.rs`; the type existed in the private fixture module. Added the matching gated export and restarted the warm test.

The typed-operations compiler then exposed missing window-publication work accounting. The erased wrapper now reports its latest batch work, initialized to zero and reset before each advance, including blocked/refused turns. Changes are in `🪟️window/🎚️config/📜️contract/🔏️pack-authority-and-publication/🦀️.rs` and `🪟️window/🎚️config/🗄️store-owners/🦀️.rs`. The existing retained-window fixture admits and cancels wrappers but does not advance store batches.

The typed-operation build compiled after the wrapper accounting repair. The next blocker was an orphan `settle_framework_reserved_admission_measured` re-export in `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🦀️.rs`, with no framework Rust definition or consumer; removed the stale name and restarted.

The Process 3D inference library test completed successfully: 8 passed, including long-chain replay, branch memoization, and preview retention. The language-neutral `process3d_inferences_tree` integration target is queued; capacity is currently held by the playground build.

The integrated `process3d_inferences_tree` target never reached compilation: the capacity manager refused after waiting, reporting 2100 MB maximum available above its floor against the 2112 MB minimum, with 11008 MB held by other applications. No integrated cases ran.

Independent reference verification: the existing `PROCESS-ARTIFACT-STEP-TREE/tree-oracle.py` was run through the repository Python tool using the cached Python 3.14, NumPy and manifold3d 4.0.0. All 8 current language-neutral tree cases agreed with the independent mesh boolean backend. The Rust integration target remains unrun.

A read-only audit of the warm native lane found only the already-run Process 3D inference library test executable; no tree integration, editor/workpiece, model, or example test executable was present. The other lane entry had no debug build.
