# XLSX Verification on the Current Checkout

## Clipboard

A copied blank cell previously produced an empty TSV string. Replaying a single-column selection that ended with a blank row also dropped that row. The neutral fixture now covers both cases. The serializer quotes empty one-cell records so both survive reparsing.

The standalone codec test reproduced the original failure using the production Rust functions. After the change, all eight fixture cases passed against Python's independent CSV reader and writer. The focused native run passed all 13 clipboard integration tests, including saved-file verification with Calamine. Openpyxl independently read the emitted workbook and checked copied values, formulas and their caches.

## Browser and Workbook Checks

The workbook, SQLite snapshot and standalone route checks passed 13 tests and 127 assertions on the current checkout. The independent TOML parser agreed with the route resolver for Base, Strict and Transitional XLSX.

The full German S browser journey passed all 57 checks. It saved the workbook, reopened the same local document after close and browser reload, and exported its archive. Artifact Tool independently reopened and recalculated the saved and resaved workbooks. It verified the edited number, the local and cross-sheet formula results of 1600.5 and the text on the renamed Memo sheet. See [German full XLSX journey](codex-german-full-acceptance.md).

The standalone XLSX browser journey passed. It booted the dedicated route, edited A1, saved, undid the edit, saved, redid the edit and saved again. Chromium reopened each workbook. Artifact Tool independently confirmed the resulting A1 values. The probe now looks for Save in both the rail and command panel and uses the platform history shortcuts. The first Save failed when the ticket-root data directory exceeded the catalog's 256-character path limit with its storage suffix. The successful run used a short, dedicated application data directory. The dedicated host was stopped after verification.

These two journeys used the earlier Office component. The separate formula-cache journey tests the freshly published build.

The first full German replay with the fresh build passed file import, edits, formatting, Undo/Redo, workbook export, and independent workbook recalculation. The exported workbook was byte-identical to the preceding successful journey's resaved workbook. Its first local reopen reached the harness's 120-second deadline while the machine reported critical memory pressure. That harness discarded click errors and reported zero windows when either the window or the success notice was missing. The revised probe keeps a bounded five-minute reopen deadline, records the actual result and load progress, and runs on a dedicated local S host with a fresh catalog. See [reopen probe diagnosis](codex-reopen-diagnosis.md) and [runtime investigation](XLSX-REOPEN-INVESTIGATION.md).

The isolated German replay passed all 57 checks with zero faults. The isolated host served the fresh Office digest before and after the replay. The same document reopened in 22 seconds after closing and in 13 seconds after reloading the browser. The resave, document archive export, and the no-document export behavior after closing all passed. Artifact Tool independently reopened and recalculated both saved workbooks, confirming `1600.5` for the local and cross-sheet formulas and the untouched text in Memo.

## Excel Formula Cache

The previous evaluator could overwrite a valid imported result when it could not evaluate a formula. The source change separates unsupported formulas from Excel errors, keeps imported caches when their known dependencies are unchanged, and clears stale caches and affected derived results. The reversible workbook mutation requests recalculation on open for automatic workbooks and preserves the explicit manual setting. Both focused calculation-properties unit tests passed, including the native mutation payload law. [Formula cache audit](codex-formula-cache-audit.md) and [ISO/IEC 29500-1 calculation properties](https://www.reginfo.gov/public/do/DownloadDocument?objectID=136723002#page=23)

The older native formula test snapshot addressed five assertions with one-based columns. The corrected test sources address cells by column name. A local replay used the repository-pinned Rust compiler and the exact libraries selected by the managed Cargo build's fingerprints. All 10 calculation tests and both XLSX interchange tests passed. Openpyxl independently checked the emitted XLSX files after an unrelated edit, a dependency edit and an edit in manual mode. The tests also reopened the XLSX files through the native codec and restored the original workbook with Undo. The redundant Cargo replay was stopped to free memory for the Office component's local compilation.

The isolated production calculation harness passed all 15 assertions. Openpyxl matched all five workbook calculation-properties projections emitted by the native tests. Ajv validated the same neutral cases and the inverse payload. The GraphQL parser accepted all 15 operations and the new operation inputs. The independent Rust ZIP and quick-xml oracle passed the four neutral cases and verified exact restoration after each accepted change. The separate jszip and fast-xml-parser replay agreed on all four cases. See [calculation harness](xlsx-calculation-facade-harness.md) and [calculation properties dispatch](codex-calculation-property-dispatch.md).

The focused browser regression uses the same Excel workbook fixture as the native edit tests. Against the earlier published component, editing only `E1` and saving gave `B1` a `#NAME?` cache where the original MEDIAN result was `3`. Both scenarios passed in Chromium with the fresh Office component digest. Openpyxl read `3` and `4` from the saved `B1:B2` caches after the unrelated edit. After the dependent edit to `A2`, it confirmed that both stale caches were cleared, the defined-name formula cached `6`, and the workbook requested full calculation on open. The browser retained both checked formulas and recorded no faults.

## Office Browser Package

`SEMIO_BUILD_MODE=prototype SEMIO_LANGUAGE=en repo ./📜️script.ts components iterate stdio-office` linked and published one Office component with zero build failures. The Office aggregate compiled after a fleet deadline and local fallback. The final WebAssembly unit completed locally after the repository's admission retry. The build used the repository's standard compiler and memory policy. See [final link admission](codex-office-link-admission.md).

The published Office core WebAssembly has SHA-256 `b891893a99984568db5357bca62ab586c62c7b6f94c8c511a806b1a43bd0b635`. The live S host returned the same digest from its Office module route. The post-fix browser regression hashes the response from the URL requested by Chromium before checking the saved workbook. The host memory guard terminated the unreserved browser probes, so the retry uses a managed memory reservation.

## Hub Matrix

The broad local run reached Chromium. The shell exposed three loaded plugins, one authored pin and 17 missing pinned programs. The first row failed without a document export action. The run was interrupted to release capacity for XLSX-specific tests. The scoped Hub matrix command's graph service had yet to admit a browser when it was cancelled to prioritize the isolated S replay. Authenticated Hub acceptance remains unverified.

## Repository Limits

The XLSX sources and ticket inputs passed `git diff --check`. The repository limits check reported a predicted 2,599 MB compile peak for the existing XLSX aggregate against its 2,048 MB budget, and three related crates within 20% of their line limit. The aggregate manifest adds only a test target in this change. The managed native compilation and the Office browser publication both ran successfully.
