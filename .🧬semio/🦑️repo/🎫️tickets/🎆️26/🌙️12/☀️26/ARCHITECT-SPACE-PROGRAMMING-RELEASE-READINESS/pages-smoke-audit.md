# Pages smoke audit

- The adjacency renderer sorts spaces by ID and formats the lower-triangle pair in that order. The sample creates IDs with a process-wide decimal serial, so a boundary such as `element-9` and `element-10` reverses lexical order. The smoke fixture assumes `Reception ↔ Waiting` and can fail even when the editor works. Match either orientation and require the same pair after the edit, or identify the pair semantically.
- The smoke collects uncaught page errors and same-origin HTTP failures, but misses failed network requests, console errors, and the shell’s refused-input warnings. The existing Play acceptance collector checks these signals; use equivalent collection and a short boot-settlement period to catch failures that occur after the ready beacon.
- `data-shell-ready` is a shell boot beacon, not proof that the example has finished loading; the subsequent text wait is the meaningful readiness witness. Keep that wait and scope it to the Architect shell rather than accepting any ready shell.

## Accessible editing and timings

The Pages browser gate now addresses the Name textbox by its localized Space context and checks that its accessible name updates on rename. It records wall-clock milliseconds across initial readiness, edit, search, validation and CSV export without imposing an uncalibrated performance budget. The browser fixture failed at the original generic-name locator under `20261226T223416991Z-1571-3pc5c2` and passed both locales with the revised locator under `20261226T223508546Z-6702-xn75hm`. Timings from this fixture are harness evidence only. Plugin performance requires the actual published cohort.

## Graph and report previews

The default edit layout includes the graph and report windows. The browser gate now checks the graph canvas and then confirms that the graph's accessible node outline mirrors a Space selection and rename made in the register. It also opens the report generator, runs the Executive Summary, and waits for the selected saved row, report kind and Sections. The English and German Chromium fixtures passed with 6 measured phases under receipt `20261226T224827844Z-68393-bcdzv2`. The real cohort is still required to prove plugin projection, live action delivery and actual timings.

## Localized report content and a real Excel download

The browser gate checks recursively rendered Executive Summary content, including its locale-specific overview heading and Space count. The catalogue test also downloads Excel and independently opens its ZIP and workbook XML. It resolves the workbook relationships, finds the elements worksheet and its name column, and requires the edited value as a data cell there. The Python fixture creates physical XLSX archives with inline strings and shared strings for the two browser locales. Both Chromium runs passed under `20261226T225158643Z-83465-w6lkvb`. This gate still needs the actual Pages cohort.

## CSV round trip and immediate boot diagnostics

The browser gate now parses the CSV download to recover the edited Space's stable ID, then uploads a single-row CSV through the native file chooser. It checks that a quoted name containing a comma, including German non-ASCII text, updates the same Space across the register, graph, and adjacency matrix without losing the prior adjacency edit. Chromium passed both locales under `20261226T225705717Z-4510-sczijr`.

The gate reports browser boot errors with the locale, last completed workflow and page diagnostics. An early harness version waited to time out on a malformed fixture script under `20261226T225530728Z-98436-ls12ip`. The repaired fixture and verifier report an injected boot fault immediately under `20261226T225705729Z-4509-3p68qz`.
