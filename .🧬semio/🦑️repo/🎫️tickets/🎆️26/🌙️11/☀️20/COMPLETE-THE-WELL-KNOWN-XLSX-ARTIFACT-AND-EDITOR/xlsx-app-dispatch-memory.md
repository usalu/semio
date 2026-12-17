# XLSX App Dispatch Memory

## Evidence and gate

The reported capacity ledger has `semio_hub_stdio_xlsx_apps|wasm32-wasip2` at 1688 MB against a 1536 MB library ceiling. This is a risk signal, not evidence that the frozen browser build failed; its outcome and a fresh measured peak remain authoritative. No build was invoked during this audit.

`🌎️hub/🧩️compositions/🗄️stdio/🗃️apps/📊️xlsx/🦀️.rs:8–17` closes six concrete `VcsArtifactApp` types in a single `dyn_enum_close!` unit: base, strict, and transitional editor/viewer pairs. The separate registration crate already compiles instance creation apart from this dispatch (`🪪️registration/🦀️.rs:1–90`). The office composition uses a nested `PluginApp` dispatch whose XLSX variant holds `StdioXlsxApps` (`🧩️extensions/💼️office/🦀️.rs:10–16`), demonstrating the composition pattern. Neighboring DOCX and PPTX still have flat six-variant dispatches; their existence does not establish their peak memory.

## Smallest candidate

If the gate actually fails, add one short-path XLSX editor-dispatch library under the existing XLSX owner, and move all three concrete editor variants into a public `StdioXlsxEditors: PluginApp` closed enum there. Keep the existing XLSX apps crate as the public parent with one `Editors(StdioXlsxEditors)` variant and its three existing concrete viewer variants. The new library depends on the dispatch macro, plugin close prelude and the three editor-owning artifact crates as actually required; the parent depends on the new library and viewer owners. Add the package to the root workspace and its dependency declaration through the repository's existing package/graph conventions, preserve path-length limits and update generated composition declarations if they are generator-owned. This is one additional codegen unit with a three-versus-three concrete split; whether both resulting peaks fit the gate must be measured, since merely moving source modules into the same crate does not split rustc code generation and editor instantiations may not have equal costs. If either unit still exceeds its ceiling, split by individual dialect into further library units based on the measured largest unit, rather than weakening the ceiling.

`dyn_enum_close!` generates a `From<VariantTy>` only for each immediate variant (dispatch proc-macro documentation, `🧰️framework/🔨️modules/🔀️dispatch/📦️packages/🦀️rust/🦀️.rs:18–20`). It does not compose `From` transitively. Therefore the three editor registrations cannot continue calling `editor_instance::<Editor, StdioXlsxApps>` unchanged: that function requires `StdioXlsxApps: From<VcsArtifactApp<EditorApp<Editor>, Editor::Members>>` (`🔌️plugin/🏗️builder/🦀️.rs:138–141`). Keep each marker's `type App = StdioXlsxApps`, call `editor_instance::<Editor, StdioXlsxEditors>(...)`, then `.map(Into::into)` to use the generated direct `From<StdioXlsxEditors> for StdioXlsxApps`. Add the editor-dispatch library as a registration dependency. All three viewer calls and the office builder registrations remain direct and unchanged. This preserves the existing `StdioXlsxApps -> StdioOfficeApps` conversion: `PluginBuilder::registered` requires only marker `App: Into<StdioOfficeApps>` and converts once (`builder/🦀️.rs:546–556`). Alternatively hand-written direct concrete-to-parent `From` implementations are possible but unnecessary. Do not change marker App to the child without adding an explicit child-to-office conversion: Rust does not chain the two conversions automatically.

## Required verification

After the frozen build completes and only if a split is needed, run the repository-controlled browser build for the same target and record measured peak for each new and parent unit, including parent/office and registration, plus final completion. Confirm workspace/lock and graph consistency and all supported native targets as appropriate. Add compile-level coverage for the three concrete editor-to-child conversions, child-to-XLSX conversion, all six marker-to-office registrations and all three unchanged viewer conversions. Exercise each registered base/strict/transitional editor and viewer through the real office plugin: definitions and identities, mounted creation, dispatched rendering and the editor mutation path; include close/cancellation behavior and the existing language-agnostic XLSX fixture/independent reader checks where applicable. Compare observed registrations and outputs to the existing fixture so the split cannot silently drop or misroute a dialect. Also verify the actual code generator or composition ownership before editing and update its authoritative source if it owns these files.

This is a proposed fallback, not an implemented or measured memory reduction. No source changes, Cargo builds, or git mutations were made.

## Implemented split

The real earlier XLSX dispatch reached 3,080 MB against a 1,536 MB library budget. The registered product now uses six compilation units, one editor/viewer dispatch and one registration unit per Base, Strict, and Transitional dialect. The native registration and Wasip2 checks passed. Fresh Wasip2 code generation and observed peak memory for all six units still need the rebuilt browser source cut.

## Editor and viewer partitions

Fresh Wasip2 code generation reported 1,919 MB for the combined Base dispatch and 2,071 MB for the combined Strict dispatch against the 1,536 MB library budget. Both components nevertheless linked. The measured source cut still predates the role partition.

The production composition declaration now gives each dialect's editor and viewer its own dispatch and registration libraries. The generator published the twelve leaf manifests and Rust files and updated the production router. The XLSX prototype reuses those same six installed role types. The five preparation laws passed with 239 assertions, including the complete 20-app registration sequence, the six single-variant XLSX declarations, and each concrete registration's sibling dependency. Locked offline Wasip2 Cargo metadata verified the twelve distinct packages. The native Wasip2 type check and measured code generation for this newer layout are pending.

The full Office and playground Wasip2 type checks subsequently passed. All six split dispatch libraries compiled as local misses and published their compiler results for the authenticated browser cut. Each stayed under the 1,536 MiB library limit.

| Dialect | Editor peak | Viewer peak |
|---|---:|---:|
| Base | 1,528.0 MiB | 1,527.0 MiB |
| Strict | 1,529.3 MiB | 1,528.3 MiB |
| Transitional | 1,530.1 MiB | 1,527.9 MiB |

These are prototype code-generation measurements under compiler attempt `8dbc27c04569`. Release-profile peaks, final component publication, and browser behavior require their own verification.
