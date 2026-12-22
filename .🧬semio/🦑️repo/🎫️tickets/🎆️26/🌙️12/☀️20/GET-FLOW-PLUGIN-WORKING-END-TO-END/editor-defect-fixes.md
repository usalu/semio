# Flow editor defect fixes (2026-12-22)

`F` = `✏️s/🔌️plugins/🌊️flow`, `A` = `F/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any`.

## 1. "Oversize" panic: unchanged, harmless with respect to document size
- `host_with_session` expects `flow_host_with_session_cold`, which only installs the baseline: `install_eval_baseline` (os flow `🖥️host/✏️host-authoring/📊️evaluation-baseline-and-publication`) refuses only `maximum_items == 0`, `maximum_depth == 0`, a non-empty pending publication or present channels. It hands over shared leases in O(1); no refusal depends on document size.
- `pending_effects` "flow cold session grant": `retain_window_tick_latches` refuses on latch-arena depth above the grant depth (4096), which follows window latches, not the document.
- Not verified: the neighbouring `.expect` calls in evaluate / flow-eval-tick depend on latch admission state (e.g. `begin_window_tick_key` with a non-terminal preview cancellation); state-dependent, not size-dependent, not exercised here.

## 2. Direct-store commands: real defect fixed
- `set-preview-off::handle` returning an empty `Emit` is unreachable (the editor refuses direct-store ids with `flow.retained.legacy-dispatch`). `extent() == None` is not silent: the framework faults `interactive-job.command-unmeasurable`.
- Root cause: the route admitted 256 work units (`FLOW_STORE_MAX_MUTATION_ITEMS`) while `extent()` answered in scan steps. SetPreviewOff refused 2+ ids, DuplicateWidget refused graphs of about 12 nodes, PatchFlowWidgets and DeleteSelection likewise (`interactive-job.command-work-capacity`).
- Fix: `FLOW_DIRECT_STORE_CAPACITY` (`ArtifactRetainedWorkCapacity`, staged edit rows) is the one declaration for contract, admission and `extent()`. The framework uses the extent only at preflight, so work steps are not capped by it.
- RemoveWidget / Disconnect are not affected: they are routed to `FlowGraphOperationWork`.
- Files: `A/✏️editor/{🗃️direct-store-emit-and-work, 🏭️direct-store-factory-and-child-group-route, 🧰️direct-store-command-work}/🦀️.rs`, `A/✏️editor/🦀️.rs`.
- Tests: `A/✏️editor/🎮️commands/🔭️node-graph-viewport/🧪️tests/🔬️unit/🦀️.rs` (two new), fixture `A/✏️editor/🧪️tests/🧫️fixtures/🧮️direct-store-capacity/🔣️.json`.
- Not verified: whether the store's own preparation footprint admits a very large DeleteSelection.

## 3. Dead extension commands: declarations removed
- The only consumer of a `flow.extension` manifest, `register_contributed_manifest` (os flow `📔️registry`), reads `contributes.schemas` and `contributes.operators`. Nothing reads `contributes.commands`, so users cannot see or invoke `*.showHelp` / `list.test`.
- Removed from the Rust manifests and their tests of the extensions text, list, logic, math, dictionary.
- Open: each extension's `🧩️component/🔣️.json` still lists them. It is generated with `🛂️.descriptor.semio` as a verified pair by the describe stage, so it was not hand-edited: run `components describe flow-extension-text flow-extension-list flow-extension-logic flow-extension-math flow-extension-dictionary`. Stale entries are inert.
- Follow-up outside this task: the framework still declares the unused `commands` contribution point (and `widgets`, `settings` are unread too).

## 4. Plugin graph manifest aligned
- `F/🕸️manifest.json` now lists exactly the nine `Widget` kind tags.
- Test `plugin_graph_manifest_lists_exactly_the_widget_kinds` in `A/🧬️schema/🧪️tests/🔬️unit/🦀️.rs` (mounted by `semio-s-artifact-flow-flow-inferences`) compares them with `Widget::variants()`.

## Compile and test results
**No Rust compile or test of these changes has run. Everything above is unverified by the compiler.**

- `repo cargo … check`: `Repository Cargo ingress unavailable: the installed repo is older than the checkout's Cargo contract … [stale-binary-contract]`.
- `repo test-rust …plugin_graph_manifest_lists_exactly_the_widget_kinds`: same refusal, `Cargo exited with code 2 before the selected test binary reported results.`
- `repo fleet run cargo check --on=any`: `no worker could take the operation: Fleet observation exceeded 8000 ms …`.
- `repo test-file` on the editor `source-contract/🟦️.ts`: no runner rule for that file, nothing ran.
- `repo run repo-mcp:install` (2 tries): 1st failed on `let chains are only allowed in Rust 2024` in `semio-framework-capacity-decision`; after that was fixed, 2nd failed on compile errors in `semio-framework-repo-test-file-plan` (4) and `semio-framework-repo-fleet-status-reader-context` (1), in-progress repo tooling that was not touched.

Once `repo` is reinstalled, check and test: `semio-s-artifact-flow-flow-editor`, `-unit-tests`, `-inferences`, and the five extension crates.

Outside the Flow plugin, one line changed to unblock the install: `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🦀️.rs` line 262, a let chain rewritten as nested `if`, same behaviour.
