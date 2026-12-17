# Mounted Paste Store Edit and History Row

12 December 2026, 21:18 UTC.

The original mounted paste failure reported zero rows matching `kind == "mutation" && applied`. The Store snapshot after paste was obtained but the test stopped at that assertion before checking cells. That terminal result does not establish that the workbook stayed unchanged.

The actual mounted artifact publication logs its edit under `typed_operation_command_kind(..., true)` in the instance emit dispatcher. The resolver preserves the registered action kind. Paste is declared `ActionKind::Clipboard`, so the history projection emits `kind = "clipboard"` even when its command entry has a durable Store edit ID. In the history projection, a row's applied state is determined from the edit position, and `HistoryPatch.edit_count` directly reads the actual Store envelope's edit list.

The mounted receipt probe and the full mixed-vacancy test now compare the Store's edit count and require a single new applied paste row with an edit ID. They print the raw history row identities and kinds. The full test still checks saved formula values with calamine, one-step undo and redo, archive reopen and history after reopening. The receipt probe still captures the operation ID, completion and terminal lanes. Run `20261212T211735823Z-62174-1t496t` installed the exact pairs before the separately named mounted Cargo target received memory. Preimages and result digests are in `🗑️generated/mounted-paste-history-edit-count/inputs.json`.

A separate native smoke fixture update was also installed before compiler admission. It uses the fixture's real original-effect producer when returning the alias and asserts actual Work denial and scalar availability against the routed cell. Native compile and runtime verification remain open for both tests.

The [mounted capacity report](xlsx-mounted-receipt-capacity-dec12.md) records the current probe run and the full fixture. Changes were confined to isolated overlays and the ticket. No conclusion is drawn about shared-source convergence or product readiness.
