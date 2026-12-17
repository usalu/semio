# Mixed XLSX fixture and lean playground

Read-only review on 2026-12-12. No browser, build, server, publication or product change. The existing `e2e-mixed-clipboard.ts` hash was `80a60339b109ac290b60cd751bc9851296324bbec586a2f75ee30c85bb9637be`. It is an executable scenario once its real prerequisites are admitted; it is not a current browser verdict.

## Exact host assumptions

The cached `stdio-xlsx` session explicitly says `hostMode: false`, no host, default `s.stdio.xlsx@ecma-376/*#editor`; cached S says `hostMode: true`, Space host/landing, with Stdio and Office. These cache files do not establish the current sealed session or its source freshness. The artifact matrix pins `stdio-office/s.stdio.xlsx@ecma-376/transitional#editor`.

The fixture calls `openViaPicker(formulaWorkbook(), name)` without the harness optional `primaryApp` argument. That path seeks shell action `openArtifactFile`, otherwise spawns Transitional XLSX through the command palette, waits for a typed file-open notice and newly mounted window IDs. Its `owner()` reads dev-only `window.__semioOsCatalogProbe.programs` and `.spawned`, selects the matrix-pinned Transitional program, then `assertOwnedProgram` requires each new window ID to resolve to that spawned instance. A primary lean app is not a spawned S program. Passing a URL for the lean default app to the unchanged fixture therefore does not demonstrate equivalent host ownership; no current browser run establishes that it can pass.

The fixture additionally requires a new persisted React local-catalog row by ID, closes window dock tabs, reopens that same ID with file-open notice and a fresh owned spawned window, reloads the URL, repeats reopen, invokes `saveArtifactFile`, requires a file-saved notice and download, and checks workbook contents with openpyxl and formulas. These assert real host natural-file, catalog, program ownership, window retirement and persistence behavior; the lean editor cannot establish those full-S assertions just by displaying an XLSX grid. React selectors such as `data-semio-local-document-id`, `data-table-cell-id` and mode-dock slots also do not qualify WGPU.

Within a matched component and dialect, the app-owned visible grid, source selection, copy/paste, displayed/formula values and single-gesture undo/redo are plausible narrow lean tests, as are locale seating and independent saved-file comparison if the corresponding controls actually exist. They require a separate lean-aware harness and observed primary-app and file-transfer semantics; no parity or current result has been shown. They do not prove host program spawning, persistence, lifecycle or production full Office. Comparing Base and Transitional as if identical also requires explicit cross-dialect evidence.

## Candidate commands and acceptance

The narrow authenticated preview candidate remains `SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off repo dev playground stdio-xlsx react prototype --source-cut` with unit cache unset. The exact existing S host owner is `repo run @semio-tech/framework-os-dev:dev-s-react-prototype`; documented source owners are `@semio-tech/plugin-registry:session-s`, `semio-hub-stdio-component:component`, `semio-hub-stdio-office-component:component`, and `workspace:components -- describe stdio-office`. These selectors are declared or previously documented, not proof their current prerequisites can be admitted or that running them is cheap. After a current receipt-qualified S host is serving, `xlsx-acceptance.sh <url> mixed-clipboard-en mixed-clipboard-de` through repo dispatch runs the existing bilingual mixed cases. Its status and generated output must be newly attributed to the actual cut and isolated profile. No command was launched here.

## Byte identity preflight

At 22:36 UTC the local shared prototype core Wasm byte hashes were:

| Component | Core Wasm SHA-256 | Component receipt SHA-256 |
| --- | --- | --- |
| stdio | `68d522f0b87c5b1068d1f9d26b028fa736530c4f6ca2b9a8086fae535badfa6e` | `6683bf5a623c197c89b6920327d8294f515123f0487aec67b600067af33530c3` |
| stdio-office | `68a49a72a548c3420a76da38a9161b473b7043d66795654c5108d17a3ce22730` | `8cc4cf67269b89dec3259a430ba839efdd94b131471a62a258714944ea697622` |
| space | `567fc2186b12d7c1f1b24c48b3736170f2f5d8ee5dfff25eebcd48ed28e04d9f` | `e8f7d1f07d1e7bb4305fdef80ea3a956a88c030b40d643226be390456aa65c86` |

These are measured bytes in `.cache/b/p/m/browser/prototype/modules/<component>/`, not source-cut certification. The receipt field `wasmSha256` names the original component, not the transpiled `.core.wasm`, so comparing these hashes directly to it is invalid. The full-S session manifest and inventories were absent at the immediately preceding local sample.

For a new candidate, use the repository managed source-cut and completion/activation checks to identify the actual package, source, descriptor, emitter, publication and URLs. After the owner reports ready, hash the exact declared local product files and fetch their exact same-origin served URLs without writing downloaded files; require the served and admitted product bytes to agree, with receipts stable before and after the check. Check the browser loads those URLs and the selected host/session rather than an old listener. A core-file match alone does not establish source freshness, proper activation, all shards, or the absence of a stale browser cache; verify every referenced asset and source receipt using the managed publication authority. Reject old cut or unadmitted staging rather than rebinding its receipt. No host was available for that HTTP comparison during this review.
