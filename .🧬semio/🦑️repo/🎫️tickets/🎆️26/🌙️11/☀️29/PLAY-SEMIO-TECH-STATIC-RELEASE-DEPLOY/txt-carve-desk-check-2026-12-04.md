# TXT Carve Desk Check (2026-12-04)

Static read only (cat, grep, find, sed, plus python for path and TOML checks over the overlay = live tree plus stage tree minus the stage deletions). Nothing compiled. Stage: `🗑️generated/s`. Design: `stdio-txt-carve-2026-12-04.md`. Rebuild script: `stdio-txt-carve-stage.py`.

## Verified clean
- `#[path]` resolution: walked every `#[path]` mount from the contract, editor, runtime and consumer roots. 2, 8, 18 and 2 files reached, none missing. Every `mod x;` has a `#[path]`. The runtime mirror's ups were recomputed from `✳️any/🏃️runtime/📦️packages/🦀️rust/🪞️mirror`: 6 to `🔖️utf-8/🦀️.rs`, 4 to `✳️any/🦀️.rs`, `🚪️io`, `👁️viewer`, and `4 + 🧬️schema/...` for the schema, mutation-support and mutations unit tests. All correct. The editor's `../../🦀️.rs` and the contract's `../../🦀️.rs` hit `✏️editor/🦀️.rs` and `📜️contract/🦀️.rs`.
- Cargo paths: every `path =` in the three new manifests resolves to a manifest. `workspace = "../../../../../../.."` (7 ups) reaches the txt workspace root. The framework paths use 12 ups, and the oracle path uses 7 ups (to `🔤️txt/🔮️oracles`).
- Cycles: contract depends on schema, mutations, inferences and examples (plus plugin and ui-locale). Editor depends on contract. Runtime depends on contract and editor. None of schema, mutations, inferences, examples or test-oracle depends on the new crates or on the stdio-txt consumer. No cycle.
- Used crates vs manifests: every `semio_*`, `pack`, `serde_json`, `store`, `protocol` and `value_derive` path used in the reachable sources of each crate is a dependency of that crate (tests map to dev-dependencies). Feature flags (`protocol-laws`, `mutation-testing`, `artifact-app-testing`, `testing`) are carried to the editor and runtime dev-dependencies.
- `crate::` paths: editor (`schema::{mutations,snapshot,diff,mutation_support}`, `examples::demo`, `artifact_kind`, `editor::txt::{modes::edit::windows::main, edit_rules}`, `STDIO_TXT_DOCUMENT_SCHEMA`) are all re-exported by the editor root or contract. Runtime (`editor::txt`, `viewer::txt`, `examples`, `schema`, `standards::v_utf_8`, `engine`, `io_registry`, `TxtApps`) resolve locally.
- Visibility: everything crossing a crate boundary is `pub` (`artifact_kind`, `TxtEditor`, `create_txt_editor`, `TXT_KIT_ACTION_ID`, `txt_example_snapshot`, `txt_command_from_action`, `txt_emit`, `TxtEditorCommand`). The only `pub(super)` items are inside the editor's own natural modules.
- Consumers of the old name outside `.cache`, `target`, generated, tickets and `Cargo.lock`: only the 4 txt crate files and the 4 JSON files, all edited in the stage. `🔒️dependencies.json` carries paths only (editor and runtime added in sorted position, old entry removed). `📋️build-owners.json` is valid JSON with the 3 new entries. No file path in the stage exceeds 118 characters; the longest reached overlay path is 189.

## Issues found and fixed (stage and script)
1. Native-build paths fixture (`📏️paths/🧪️tests/🧫️fixtures/🔣️.json`, `admitted`): the rename left `-runtime` after `-schema` (list is alphabetical within the txt group) and omitted the two new packages `-contract` and `-editor`, so the path-length test would not cover them. Fixed: `-contract`, `-editor` before `-examples`, `-runtime` before `-schema`. `stdio-txt-carve-stage.py` has a matching post-step (appended, with a JSON check).

No other defects were found in the sources, manifests or JSON.

## Remaining compile and land risks
- Nothing has been compiled. `Cargo.lock` is missing for about 189 workspaces (lock generation was killed by the memory warden). Lock, typecheck and tests are all still pending.
- Landing: live `📋️build-owners.json` moved after checkout (it now has a `semio-s-artifact-cad-cad-transformation` entry the stage lacks). `repo land` needs `--rebase`, or re-run checkout and the script. The other 13 bases still match.
- The admission carving list (`🎟️admission/🧬️schema/🔣️.json`, 2 entries) now names `-runtime` with the old whole-crate peaks (2705 MB wasip2, 2498 MB unknown). Editor and contract are unlisted: the policy is `report` mode, so a new peak over 1536 MB is reported, not refused, but the entries may turn stale once runtime is measured (the list may only shrink). Same for `nativeReleaseCodegenOverrides` (8 units, runtime only; editor was not given one).
- Orphan and glob behaviour is untested: `TxtEditor` impls live in the editor crate, `TxtApps` and `dyn_enum_close!` instantiate it in runtime; `pub use component::*` in the editor exports only `pub` items, which is all the tests and runtime use.
- Warnings only: the editor and runtime keep `extern crate ... as dsl` and `value_derive` aliases even where no source uses them (kept because macro expansions may reference them; `rust_2018_idioms` would warn). Unused dependencies: runtime has `-examples` (examples now come from contract) plus dev-dependencies `trace`, `ui-scene` and `test-oracle`; editor has dev-dependency `ui-scene`. Harmless; trim after the first green build.
- `repo limits` on the overlay has not been run (needs locks).

## Follow-up 1: dependency and `extern crate` decisions (read from macro sources)
Macro sources read: value derive tree (`🌱️value/✨️derive`, incl. expansion) emits only `::semio_framework_value` (and `::semio_framework_pack_json` for `NativeJsonBorrow`, unused here). `dsl` derive emits `::semio_framework_dsl_record` and `::semio_framework_value`. `async_test` emits std only. `dyn_enum_close!` (dispatch) pastes the `PluginApp` signatures captured in the plugin reactor, which name `semio_framework_job::` (75 times), `semio_os_kernel::`, `semio_framework::`, `semio_framework_value::` and prelude-imported `semio_plugin_*` names. The `macro_rules!` used (`derive_artifact_facets`, `retained_command_factory_admission`, `with_authoring_identity`, `history_edit_acceptance_law`, `fixture_text`, `snapshot_editing_bounded_first_step_tool_proofs`) use `$crate::` or the caller's `semio_plugin`, `semio_framework_diagnostic`, `protocol` and `store` aliases.

Correction: the first pass removed `semio-framework-job` from runtime. That was a real defect: `dyn_enum_close!` in the runtime root needs it. Restored and the script no longer strips it.

| Crate | Item | Decision | Reason |
|---|---|---|---|
| runtime | `semio-framework-job` | keep | `dyn_enum_close!` signatures use `semio_framework_job::`; not in the plugin prelude |
| runtime | `semio-os-kernel`, `semio-framework`, `semio-framework-value`, `semio-framework-diagnostic` | keep | signatures, `RetireOwned` expansion, `derive_artifact_facets!` |
| runtime | `semio-framework-dsl-record`, `-dsl-record-derive` | remove | `DslRecord`/`DslDiff` appear only in a doc comment; no `sparse_record_diff!`-style macro used |
| runtime | `semio-framework-action-bus`, `-schema`, `-schema-composition`, `-schema-state`, `semio-s-artifact-stdio-binary` | remove | never named in sources or expansions (`$crate::__action_bus` resolves inside plugin) |
| runtime | `semio-framework-value-derive` and `extern crate ... as value_derive` | remove | no `value_derive::` use; `RetireOwned` comes via `semio_framework_value`, expansion needs only that crate |
| runtime | `semio-s-artifact-stdio-txt-examples` | remove | examples come through contract |
| runtime | `extern crate ... as dsl`, `protocol`, `store` | keep | used by io, viewer, unit tests, `derive_artifact_facets!` |
| runtime | dev `-trace`, `-ui-scene`, `-test-oracle` | remove | not used by reachable test sources or test macros |
| runtime | dev `async-macros`, `test-fixtures`, `os-kernel`, `plugin`, `stdio-contract` | keep | `async_test`, `fixture_text!`, laws |
| editor | `extern crate ... as dsl` | remove | no `dsl::` in sources or in the `ToValue`/`FromValue`/`RetireOwned` expansions |
| editor | `protocol`, `store`, `value_derive` aliases | keep | used by sources |
| editor | `semio-framework-2d-compute`, `-job`, `-diagnostic`, `-value`, `-artifact-reference`, `pack`, `ui-locale` | keep | named in sources |
| editor | dev `semio-ui-scene` | remove | its only user is a test mounted by the inferences crate |
| editor | dev `async-macros`, `test-oracle`, `serde_json`, `os-kernel`, `plugin`, `stdio-contract` | keep | tests and `with_authoring_identity!` |
| contract | all | keep | every dependency is named in its two sources |

`stdio-txt-carve-stage.py` reproduces all of this (removal loop, restored job, lib edits).

## Follow-up 2: entries to re-measure after the timed compiles
No numbers were invented; the values below are the old whole-crate ones carried by the rename.
1. `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json`, `definitions.Policy.const.unitCeiling.carving`:
   - index 12: `crate semio_s_artifact_stdio_txt_runtime`, `target wasm32-wasip2`, keys `measuredMegabytes` (2705), `budgetMegabytes` (2900), `action` (`split-app-fleet`). Refill from the runtime peak; delete the entry if runtime fits the 1536 MB library budget (stale entries fail).
   - index 118: same crate, `target wasm32-unknown-unknown`, `measuredMegabytes` (2498), `budgetMegabytes` (2748), `action` (`split-tests`). Same rule.
   - editor and contract: add entries (`crate semio_s_artifact_stdio_txt_editor` / `_contract`, both targets, `measuredMegabytes`, `budgetMegabytes` at most 10 percent above, `action`) only if a peak is above 1536 MB.
2. `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🧬️schema/🔣️.json`, `nativeReleaseCodegenOverrides[0]` (`owner 🌎️hub/Cargo.toml`, `package semio-s-artifact-stdio-txt-runtime`, `codegenUnits` 8): decide whether runtime keeps 8 units and whether editor and contract need an override; each added override needs the same fixture change.
3. `.../🦀️profile/🧪️tests/🔣️release-codegen.json`: keys `package` (runtime) and `units` (8), plus `cases`, must follow item 2.
4. Ticket baseline in `stdio-txt-carve-2026-12-04.md` (66.7 s, 1,567 MiB for the old crate): fill the after-values per crate.
