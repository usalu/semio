# 🔎️ Compile errors by reading: landing steps 5 to 22 (2026-12-23)

No cargo, no `tsc`. Three certain errors, all fixed in corrected copies. Owner patches are untouched.

## Errors found

| Step | Place | Why it fails | Fix | Corrected copy |
| --- | --- | --- | --- | --- |
| 8 | PDF `📄️natural-route/🦀️.rs`, `natural_file_route_holds_a_source_receipt_only_while_a_command_is_owned` | `let mut page = driver.next_page();` is a `Result`; `shard_turn(.., &mut page)` and the later `page = ..ok().flatten()` need the `Option` | `.expect("the host owner produces its first page")` | `receipt-race.landing.patch` |
| 9 | `🔌️PluginRuntime/📥️invocation-frames/started-operation.ts` | it reads `PluginDispatchHintV1["onOperationStarted"]`, which does not exist. Nothing but its own test imported it; step 9 imports it, so `tsc` sees it, and the new callback `(started) =>` has no type | the file declares `StartedOperationV1` and takes that callback type | `import-lane.landing.patch` |
| 15 | `🍃️shell-tests-chrome-6/🦀️.rs` | the new law in `🧪️wgpu-fault-notices` calls `classify_publication_fault_notice`, which this test crate does not import | added to its `use` list | `wgpu-rust-refusal-notice.landing.patch` |

The TypeScript error needs no patch of step 9 to exist in the live tree already; if the test folder of `📥️invocation-frames` is typechecked, it fails today too.

## Verified
- All 36 steps apply with `land.py check`, my three copies included.
- Steps 1 to 22 applied group by group on a fresh clone of `base` (clone deleted afterwards).
- 84 changed `.rs` files of steps 5 to 22 parse (`rustc -Zparse-crate-root-only`), no new failure. This is syntax only.

## Checked (searched the whole tree by name)
| Step | Items | Result |
| --- | --- | --- |
| 7 | `broadcast` receiver/sender replaced by the new queue: field types, `subscribe`, `subscribe_key`, `pump_events_key` (1 caller), `pump_events` (3), `events.send` (26), channel makers in 9 test files | ok |
| 7 | `call_js_bytes` (2 callers), `apply_mutations`, archive load, `ProgramFault` literals on both targets, `sync_retry_at_ms`, `HubJournal`, `document_link_reopens`, fixture paths, `semio-os-mcp` test dependencies | ok |
| 8 | `drive_raw_media` (1 caller), `natural_source::drive` (1), the new law's types and helpers | 1 error |
| 14 | `presented_device`, `device_named_layout`, `DockState::from_layout`, crate dependencies | ok |
| 15 | `OperationPublication` literals (6), `note_publication_fault` (2), test imports | 1 error |
| 16 | ledger moved to `📒️facts` (also built for wasm), `SpawnedJobRow.waiting` (1 literal), serde dependencies of both crates, new `[[test]]` | ok |
| 17 | the deleted file has no mount | ok |
| 18 | `PdfFault`: 60 variants = `ALL` = `code`, `english`, `german`; no other match; `ShellSide.pages` in every literal; removed `refusal()` method has no caller | ok |
| 20 to 22 | new fields `job`, `job_faults_told` (1 literal each), `queue_original_media` (1 caller each level), `generic_import_notice`, `original_media_extensions`, `of_original_media` lifetimes | ok |
| 5, 6 | `ArtifactState` (1 constructor), new event variants and worker messages, `FolderReadBackPortsV1` and its removed outcome `cancelled`, new notice keys | ok |
| 9 to 13, 16, 19, 21, 22 (TS) | exports and paths of new imports, `viewOnly`, async `drive.observe` callers, router constructor, worker message decoder | 1 error |

## Only a compiler can settle
- Borrow and `Send` inference in the queue (`📬️event-delivery`), the MCP pump and the new PDF laws: read, no problem seen.
- Lint warnings are likely, for example an unused `Receipt` import in the step 8 law and `useless_conversion` on `map_err(ProgramFault::from)` on wasm. No touched crate was seen to deny them.
- TypeScript structural checks on large unions (read-back ports, worker messages).

## Not checked
- New and changed TypeScript **test** files were not read for type errors.
- Fixtures against the structs that read them (a runtime matter).
- wasm-only code beyond the items above; Windows and Linux `cfg`.
- Steps 23 to 36 (other agents).

The "Corrected copies" table in `LANDING-ALL.md` was not edited.
