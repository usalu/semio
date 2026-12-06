# Norm Browser Route Suite (2026-12-05)

Checked-in, schema-first, language-agnostic browser suite for the Norm plugin routes, replacing the ticket-only scripts as the route contract.

## Location

`✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/`

- `🧬️schema/🔣️.json`: closed schemas (Policy const with timeouts, fault pattern, launch args; Route, Remedy, Evidence, RemedyEvidence, Verdict, Table).
- `🧫️fixtures/🔣️.json`: the one case table: 15 route rows (din4108 din16798 din18599 en1990-en1999 iso16757 vdi3805; din18599 carries its geometry alternative `compliant-two-zone` and curated label `Demo`), the EN 1992 remedy case, 19 synthetic route evidence rows and 12 remedy evidence rows each with the verdict they must receive.
- `⚖️verdict/🟦️.ts`: pure verdicts (`failedRouteChecksV1`, `failedRemedyChecksV1`).
- `🏃️driver/🟦️.ts`: Playwright driver (`probeNormRouteV1`, `probeNormRemedyV1`, base URL, route selection).
- `🐍️.py`: independent stdlib Python oracle (table completeness plus every verdict row re-derived without shared code).
- `🧪️tests/🟦️.ts`: the bun test file.

## Checks per standard

1. route-loads: the shell publishes `data-shell-ready` for the route, no shell error.
2. canvas-draws: a visible `canvas[data-world-geometry-drawn]` with vertices > 0 and a matching revision.
3. picker-roundtrip: the navbar fixture picker selects a distinct enabled example and restores the curated one, each with a new drawn geometry revision.
4. archive-receipts: three archive load acknowledgements (initial, selected, restored), observed by instrumenting `🧾️app-channel/🧳️archive-transfer`.
5. zero-faults: no console error, page error, crash, semantic or authority failure, refused input, failed local request or HTTP >= 400, no probe error.
6. pane: no `[data-layered-pane-error]`, overview button visible, at least one window body mounted.

Plus `remedy-apply-undo` for EN 1992 (failing fixture over 100 percent, Apply to at most 100 percent with a passing status, Undo restores the exact utilization and failing status, four consecutive new geometry revisions, `setActiveExample`, `setSelectedCheckIndex` and `applyRemedy` applied, no faults).

## Running

Base URL comes from `PLAYWRIGHT_BASE_URL` (the variable the Play acceptance run supplies); without it the browser tests are skipped (visible as skipped, never passed). `NORM_ROUTE_IDS=a,b` selects routes. The plain `repo test-file` budget is finite (about 6 to 12 minutes depending on load), so run the 15 routes in batches:

```
PLAYWRIGHT_BASE_URL=http://127.0.0.1:6033 NORM_ROUTE_IDS=din4108,din16798,din18599,en1990,en1991 repo test-file ✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️.ts
```

Chromium and the `playwright` package come from the Play package and the checkout browsers folder (`PLAYWRIGHT_BROWSERS_PATH` is defaulted).

## Results against the live preview http://127.0.0.1:6033 (not restarted)

- Offline: 4 pass, 0 fail, 16 skipped (schema, verdict rows, Python oracle, selection).
- Live batches via `repo test-file`: din4108 din16798 din18599 en1992 en1993 en1994 en1995 en1996 en1997 en1999 iso16757 vdi3805 passed; the EN 1992 remedy Apply/Undo passed (batch with en1992: 10 pass, 0 fail); en1990, en1991 and en1998 first failed with an unhandled `Response has been disposed` from the archive route handler racing the page close (harness defect), then passed after the handler was guarded and routes were removed before closing (3 routes + 4 offline + remedy skipped by selection: 8 pass, 0 fail). All 15 routes and the remedy therefore passed.
- Harness findings fixed on the way: shell wait raised to 240 s (a cold first load under host load exceeded 120 s once); the overview button is read before the picker interaction (it is not visible afterwards).
- Not covered: the generic Play acceptance `boots <pane>` pane tests are not delegated; the pane check here is the structural one above.
