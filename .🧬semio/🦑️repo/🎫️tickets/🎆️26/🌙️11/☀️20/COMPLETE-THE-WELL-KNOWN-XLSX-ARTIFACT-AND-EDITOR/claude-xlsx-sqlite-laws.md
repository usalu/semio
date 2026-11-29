# XLSX sqlite_laws: two failing tests fixed

Gate `repo run @semio-tech/stdio-xlsx-rs:test-snapshot-sqlite --lang=en`, 20 tests, 2 failed before.

## 1. `..._exact_profile_neutral_cases_preserve_native_policy_diagnostics`
- Root cause: the Rust test built the workbook with `build_minimal_xlsx(XlsxWorkbook::default())`, which has no `<sheet r:id>`. The validator (Rust `subset/🦀️.rs`, TS twin `subset/🟦️.ts`) reports `relationships-namespace-mismatch` only for actually used `r:id` attributes (correct), so one of the two expected diagnostics was missing.
- Fix (test input only, fixture untouched): the Rust test now replaces the workbook root children with `sheets/sheet name=Sheet1 sheetId=1 r:id=rId1`, the same shape the TS twin test builds.

## 2. `..._deep_erased_native_input_output_are_interior_cancellable` (SIGABRT, stack overflow)
- Measured with the macOS crash report of the aborted test binary (symbolised stack, 89 frames): the recursion is production code, `RetireOwned::retirement_ready` derived for the self-recursive `XmlNode` (called by `ControlledRetirement::next_demand` from `retire_inputs` during the erased decode). The derive recurses through `children: Vec<XmlNode>` (`Vec::retirement_ready` iterates its elements), so a 8192-deep tree needs 8192 nested frames. `retirement_cold_bytes` / `retirement_cold_release` recurse the same way.
- Note: an earlier research note (`GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/🌱️pdf-value-ownership.md`) attributed the abort to fixed debug frames only; the real recursion hid behind that and shows only when the stack budget is tight.
- Fix in the framework derive (`🧰️framework/🔨️modules/🌱️value/✨️derive/🦀️.rs`, `🧬️retained-clone/🦀️.rs`): new container attribute `#[retire_owned(recursive)]` declares a self-recursive plain-data type: `retirement_ready` is constant `true`, `retirement_cold_bytes` is `None`, so retirement always runs through the iterative cursor (the cold fast path is never taken for such a type). Applied to `XmlNode` (`📰️xml/.../🧬️schema/📸️snapshot/🦀️.rs`); every artifact sharing `XmlNode` (docx, pptx, svg, ...) benefits.
- Test (`🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs`): the pipeline became `deep_native_pipeline(plan, depth, stack)`, which probes the stack pointer at every control checkpoint and returns the peak stack used. The test runs depth 1 on a 64 MiB stack to measure the fixed owner chain, then depth 8192 on a thread of exactly `flat + smallStackBytes` (262144, the fixture value). Any recursion proportional to depth overflows (abort); the fixed debug-frame cost of the owner chain (about 1 to 2 MiB measured earlier) is no longer charged to the depth budget. Cancellation and round-trip assertions run in both passes unchanged.

## Results
- `repo cargo ... test -p semio-s-artifact-stdio-xlsx --test sqlite_laws -- -q profile_neutral deep_erased`: exit 0, `2 passed; 0 failed; 18 filtered out` (log: `🗑️generated/sl7.log`).
- Full gate: see the final line of this file.

## Files changed
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs`
- `🧰️framework/🔨️modules/🌱️value/✨️derive/🦀️.rs`
- `🧰️framework/🔨️modules/🌱️value/✨️derive/🧬️retained-clone/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/🦀️.rs`

## Full gate
`test-snapshot-sqlite` gate: exit 0, `Successfully ran target test-snapshot-sqlite` (log `🗑️generated/acceptance/gate-rs-sqlite2.log`).

## Round 2: `gate-rs-test` (`base_io_laws`) failures

### Failure 2 `a_conformance_gate_that_refuses_withholds_the_snapshot` ("the decoder retires everything it owns"): caused by my first derive
- `#[retire_owned(recursive)]` returned `None` for cold bytes unconditionally, so every `XmlNode` subtree of the decoded LARGE_GRID retired node by node through the cursor (one item of the recipient stock each). The test's retire loop (200 000 turns, 2^20 item stock) ran out before the terminal state (the `[LGUEST4-BIRTH]` grants show the item stock draining about 9 per turn).
- Fix (derive `🧬️retained-clone/🦀️.rs`): the cold quote of a `recursive` type is now depth-bounded (thread-local depth guard, limit 64 nested quotes; deeper returns `None`). Shallow trees (every real worksheet) take the original O(1)-step cold release again and are quoted exactly as before; a tree deeper than 64 gets `None` for the whole tree and retires iteratively through the cursor (stack safe). Readiness stays constant `true`. The stack-safety test of round 1 still holds (depth 8192 yields `None`).

### Failure 1 `small_inputs_keep_the_synchronous_owner_and_large_inputs_get_the_controlled_one` ("requires paid terminal closure"): not caused by my change
- The test (unchanged since 2026-11-25) opens a `OriginalWorkFixture::hosted` scope and retires the decoder but never calls `drop(decoder); scope.finish();`, which every sibling test does. The fixture caller's `Drop` (committed 2026-11-28) now asserts paid closure. Fix is in the test: added `drop(decoder); scope.finish();` (`🧪️tests/🔬️controlled-import/🦀️.rs`).

### Third latent failure found by `--no-fail-fast`: `the_xml_cursor_builds_exactly_the_whole_document_parse_at_every_budget`
- The fixture `<!DOCTYPE note [<!ELEMENT note (#PCDATA)>]>` is refused by the whole-document parse ("only typed ENTITY declarations are modeled"); this is the committed parser contract. Test input changed to the modeled form `<!DOCTYPE note [<!ENTITY e "v">]>` (same file).

### Results (via `repo cargo`, prototype, shared store)
- `--test base_io_laws --no-fail-fast`: 18 passed, 0 failed.
- `--manifest-path xlsx/Cargo.toml --workspace --no-fail-fast`: base_io_laws 18/0, model_laws 31/0, mutation_laws 36/0, sqlite_laws 20/0, base lib 50/0, base-model 9/0, base-mutations 1/0, strict 25/0, strict-mutations 12/0, transitional lib 37 passed / 1 failed, remaining targets 0 tests.
- The one failure: `transitional ... media_in_of_the_small_budget_workbook_completes_under_the_interactive_grant`: `interactive-job.producer-unfunded: 'import-media' producer stalled for 256 turns; offered items=0 ...` (plugin job framework, `🔌️plugin/🧵️instance/👷️jobs/📥️staging/🧾️typed-operations`). Not caused by my change: that test already failed before it (SIGTRAP drop panic, see `claude-xlsx-native-green.md`), the workbook XML is far shallower than 64 so quoting and retirement are identical to the pre-change derive, and the symptom is job-scheduler funding. Left to the job/cleanup-pump owners.
- docx, pptx, svg test crates do not compile at all right now, for reasons independent of `XmlNode`: docx fails in `semio-os-store-one-item` (arity errors from another agent's in-flight store edit); pptx test sources reference removed items (`opc_layer::with_demo_entries`, `PptxSlide`, ...); svg test sources call removed/renamed functions (`encode_snapshot`, `decode_snapshot`, arity changes). Logs: `🗑️generated/fam-docx.log`, `fam-pptx.log`, `fam-svg.log`. So no pass/fail counts exist for them.

### `repo run @semio-tech/stdio-xlsx-rs:test --lang=en` (log `🗑️generated/acceptance/gate-rs-test4.log`): exit 1, not green
- Compiled and started `Starting 230 tests across 9 binaries` (nextest profile `fundamental`, no fail-fast stop this time), then the wrapper killed it: `cargo exceeded its 15000ms budget` (`Budget of 15 s used up after 18 s on the wall clock`, host load 13.6 on 10 cores). No per-test verdict was printed, so the run neither confirms nor contradicts the per-binary results above. Expected remaining red inside it: the transitional `media_in_of_the_small_budget_workbook_completes_under_the_interactive_grant` (about 70 s on this host, far above a 15 s budget; plugin job framework issue, see above).
- Open for the coordinator: (a) the plugin-job `producer-unfunded` stall in the transitional MediaIn test, (b) the 15 s `fundamental` budget versus that test's runtime, (c) docx/pptx/svg test crates that do not compile for independent reasons.
