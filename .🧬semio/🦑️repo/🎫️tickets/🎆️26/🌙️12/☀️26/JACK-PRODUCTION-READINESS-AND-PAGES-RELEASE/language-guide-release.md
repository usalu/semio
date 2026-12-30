# Jack query syntax guide

Stage `mm` adds four runnable examples to the existing English and German reference. They demonstrate clause pipelines, distinct sorted paging, optional graph patterns, lists and maps, and a query with an editable JSON parameter. Each example uses the playground's existing example state. Browser checks confirm opening it preserves the saved draft, requires explicit Run, and allows returning to the draft with its original parameter input.

The neutral fixture specifies query text, row order, columns, parameter values and localized headings. The baseline DOM check in `20261229T121609586Z-77610-az2khv` found no guide examples. The corrected reference and draft handoff passed in `20261229T121735391Z-82860-9ul3rx`. All 27 source gates passed in `20261229T121944899Z-97666-ifgnvd`. The four fixtures also passed the real manifest-bound Jack Wasm and independent SQLite queries.

Isolated Pages candidate `083dc53931a081a6` has 191 files and 72,884,511 bytes. Its delta from `605681ad7aeaa06e` is the generated root, fallback and service worker plus the authored playground app, example catalogue and reference HTML/JS. The full editor and preview compiler binaries came from the verified baseline. Chromium, Firefox and WebKit at 390 pixels verified both languages, example text, keyboard navigation to the parameter example, real Wasm output and draft restoration. Chromium also passed axe on both guide locales. The browser test checked actual served bytes against the candidate manifest. All 11 manifest-bound Wasm release checks passed on the candidate.

The six changed source files entered the normal Repo landing gate. The deployment checkout still contains the prior verified site while fresh component and publication work proceeds.

Landing run `20261229T122104578Z-9994-rpj817`.

Chromium also passed with an active service worker after all preview assets were cached, the server was made unavailable, and browser network access was disabled. The reference loaded in both languages and the parameter example ran through the cached Wasm; the original draft and parameters were restored. The first offline-only harness timed out before confirming readiness. The corrected harness serves the full manifest closure, waits for the real preview worker, and checks cache completion before shutting off the origin.
