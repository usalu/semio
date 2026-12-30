# DWG native browser regression

The scenario and language-neutral gesture data live in `✏️s/🧑‍💻dev/🎭️variants/🖊️stdio-dwg/🧪️tests/🌐️native-browser`. It first draws a seed line and saves the editor's supported new drawing to native AC1024 bytes in one browser context, opens those bytes in a fresh context, draws a line, saves, and reopens in a third context. It checks signatures, changed bytes, and that Chromium's reopened canvas differs from the original empty canvas; it does not demand pixel equality across saves.

Run against a locally staged DWG release with the alternate DWG editor components, from the repository root:

`SEMIO_DWG_BROWSER_ORIGIN=http://127.0.0.1:PORT repo test-file --language=en -- '✏️s/🧑‍💻dev/🎭️variants/🖊️stdio-dwg/🧪️tests/🌐️native-browser/🟦️.test.ts'`

Without the origin the test is skipped. TypeScript transpilation produced no syntactic diagnostics. The repo test-file dry-run request stalled while the release build waited for fleet capacity; the browser scenario has not been run against the real site. Selectors, opening completion and the screenshot witness remain unvalidated. A changed screenshot is a weak geometric witness and can differ for reasons other than the line; it does not establish semantic line preservation. The existing independent acadrust oracle is a Rust unit-test helper, not a callable browser/test-file interface for arbitrary downloaded bytes. An independent semantic assertion requires exposing that oracle through the repository test interface or an equivalent supported reader. This scenario must not be reported as a passing end-to-end semantic test until that assertion and a staged run exist.

Set `SEMIO_DWG_ROUND_TRIP_DIR` to the ticket’s `🗑️generated` test folder to write `seed.dwg` and `edited.dwg` after the browser round trip and its assertions pass. The independent acadrust oracle can consume this pair. Remove the generated folder after validation.

The managed source-cut run 70579 is already in progress. Loopback ports 6244, 6344, 3000, 4173, 5173 and 8080 did not serve an origin when checked; no second build was started. The updated test transpiles without syntactic diagnostics.

A focused strict TypeScript check passed for the browser test in run 20261226T233439778Z-27989-4pi27i after removing a stray duplicate call and identifying the Playwright browser type at its dynamic loader boundary. The release origin is still unavailable, so Chromium has yet to exercise this scenario.

The architectural case now first downloads the opened document unchanged and compares all bytes to the committed source. It then uses the existing edited save, reopen and independent acadrust verification. The browser cases were discovered, but neither ran without the DWG release origin.

The packed release verifier now generates a real AC1024 MTEXT file with a typed proxy graphic through the existing Rust/acadrust regression and hands it to a third Chromium case. This case requires the loaded-content warning, a byte-identical download before edits, and a refusal with no download after editing. Both the actual writer test and Chromium case require an active native runtime. The updated browser tests strictly type-check; the release has yet to reach the origin stage.
