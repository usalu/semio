# 🔬️ Review of `Z/integration-2` (2026-12-22)

Reading only: no Cargo, no compile, no Rust test ran. Defects are fixed in the stage (283 files now). The live tree is unchanged except this file.

`B` = XLSX base subset, `E` = `B/✏️editor`, `S` = `B/🧬️schema`, `W` = framework `📺️renderer/…/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging`.

## Defects found and fixed

| # | Where | Defect | Fix |
|---|---|---|---|
| 1 | `S/🧬️mutations/🧮️recalculation/⚡️bulk-caches` | `XlsxCell` reached the module only through a `#[cfg(any(test, feature = "testkit"))]` import of the mutation root: non-test builds fail (E0412), test builds hide it | Imported explicitly |
| 2 | `E/🔎️find/{🦀️.rs,job.rs,session.rs}`, `E/📑️delimited` | `&SharedStringTable` passed where `&[String]` was expected (E0308) | Functions take `&(impl SharedStringSource + ?Sized)` |
| 3 | `W/🔀️actions/…`, `W/🔲️windows/…`, `W/🪝️window-actions/…` (6 literals, 4 files, added to the stage) | `ViewModel` gained `host_clock` (E0063). These break the native shell, not XLSX | `host_clock: None` |
| 4 | `…/🧳️wasm-program-exchange/🦀️.rs` | CRLF became LF, the whole file diffed | CRLF restored |
| 5 | Interpreter `✍️input-views/🟦️.tsx` `draftKey` | Escape never reached a dismissible region from its own clean field; its DOM test failed | Lets Escape through when there is no draft |
| 6 | `S/🧬️mutations/🟦️.ts` | `XlsxLineRestore.chain` lacked `relationshipType` | Added |

## Checked

- Editor roots of Base, Strict, Transitional: trait methods, native factory blocks, cross-crate paths and visibility, grid request, `bounded_native_editing_editor!` arguments, host context.
- Commands crate: enum, action ids, wire size, binary codec, roster; all 15 variants matched.
- Grid window root and macros; editor grid window against `render_data_grid` and the grid types; viewer call sites.
- `find` job, session and matching against their callees; recalculation, bulk caches, array routing, clipboard write and paste (borrows, `Copy` closures), `sheet-index`, `changed-rows`, the ordered apply in the diff, `line` commands.
- Framework and non-XLSX callers of changed signatures (whole repository); trait impls and derives of the new mutations and jobs; test helpers and mounts.
- Module tree of every XLSX crate over stage plus live: all mounts resolve, no missing dependency (the `semio_format` hits are path segments). rustfmt parses the edited files.
- TypeScript: by reading; 82 rule tests, 48 grid DOM and 84 keyboard/view tests pass (own vitest harness with stubs).

## Not checked

- Bodies, or only greps of: `data` (job, sort, filter, tables, view), `sheet-view`, `formula-entry`, `cell-rules`, `delimited` work and surface, `line-edit`, `set-sheet-layout`, `data-region`, calculation changes (dependency chain, statistics), import/export serializers, inference changes.
- Most fixture values and expected test output; `tsc`; wgpu parity of fix 5.
- Generated mirrors: the schema index lacks the new leaf `$id`s (`repo run @semio-tech/dsl-derive-rs:generate-schema-index`); `ViewModel` mirrors lack `hostClock`; `📖️.grammar.semio` `create-array-formula` lacks `dynamic`.
- The live tree imports renderer modules that do not exist yet (blocker `g1-m11-600`).

## Ten most likely remaining compile errors

None is a confirmed defect; these are where rustc is most likely to object.

| # | Place | Risk |
|---|---|---|
| 1 | `E/🗃️data/job.rs:1-460` | Least-read new logic |
| 2 | `S/🧬️mutations/📐️line-edit/worksheet.rs` | 600 new lines, unread |
| 3 | `S/🧬️mutations/🗃️data-region/{table,sort,filter,cells}.rs` | 1100 new lines, unread |
| 4 | `S/🧬️mutations/📐️set-sheet-layout/🦀️.rs:519` | `inverse_document` result handling; signature exists (xml diff `:279`), use not read |
| 5 | `E/🪟️grid-window/🦀️.rs:17` | `transient_root!` without `retained`: derive bounds of the boxed sessions |
| 6 | `E/🎭️modes/✏️edit/🪟️windows/🪟️main/🦀️.rs:244` | `view_args` closure against `&dyn Fn` and the mutable borrow of the sheet index |
| 7 | `E/🔎️find/job.rs:491`, `E/🗃️data/job.rs:533` | `admit_retained_tool_producer` arguments |
| 8 | `E/⚡️sheet-index/🦀️.rs:58` | `RetireOwned` derive on nested layout types; returned node lifetime in `row_stream` |
| 9 | framework `📊️table/🧮️data-grid/🦀️.rs` | Closure lifetimes and inference |
| 10 | root `Cargo.lock` / XLSX `Cargo.lock` | A `--locked` build may refuse the new `csv-snapshot` and `worksheet-cells` edges |
