# XLSX browser acceptance identity

The previous XLSX export verifier accepted a matching name anywhere on the elements sheet, even if it belonged to a different Space. The independently assembled wrong-ID workbook demonstrated that false positive (`20261228T142801573Z-66178-kgq518`).

The verifier now uses the identity obtained from the exported CSV, requires unique id and name headers, and requires exactly one row with that ID and its expected name. The neutral fixture covers reordered columns, quoted and Unicode text, wrong identity, duplicate identity, duplicate id header and wrong name. jsdom independently reads the assembled XML. The fixture and existing bilingual workbook tests passed nine tests (`20261228T142835846Z-67981-ysvw8x`); syntax transpilation reported no errors (`20261228T142859695Z-69961-m5o9yw`).

The existing local historical POC preview also passed the strengthened real CSV/XLSX identity check, then its XLSX import/save/reopen probe (`20261228T142923450Z-71133-t0eddh`). That preview is explicitly not the current release; the new assertion has not run on the production Pages cohort. All changes are ticket-local acceptance tooling, with no production runtime edits.
