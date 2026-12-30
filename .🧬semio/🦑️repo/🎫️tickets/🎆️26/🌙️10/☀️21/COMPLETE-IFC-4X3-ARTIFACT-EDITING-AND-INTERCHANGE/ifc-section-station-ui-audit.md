# Two-station section range editor

Ticket-only candidate. The editor admits only the owner-proved, private two-station straight IFC4.3 section path. It uses the existing history transaction, preview staging, selection and unload draft guards. It does not extend mapped/shared ownership or edit other section representations. English and German labels have no default language.

## Frozen source inputs

- UI transformer `ifc-section-station-ui-overlay.ts`: SHA-256 `c95b598207a187d745d9c5d21a002c15a0059b62491597765f2db0dff76a8027`; exports `stationApp` and `stationHtml`.
- Guarded map `ifc-section-station-ui-portable.ts`: SHA-256 `c34ba0ab243d319c47ff380c9a2a32df13e5a40088483396b24c71655485c26f`.
- Owner proof `ifc-section-station-edit-candidate.ts`: SHA-256 `da436a9fe7b2c359dea69f0e473510ab9caf0463de020d2213618e7c265e0cda`.
- Retained token splice `ifc-section-station-source-overlay.ts`: SHA-256 `18126a37e818115e69c9ddfcc785d0e29bcd168050f57043b4b03a0309c7972a`.
- App preimage `d09622f0c3a3ffd8253da50be8d6c823a60b4768554e6a9e77259edfe3c097ee`, postimage `0fb94f531a4b351d7e27d83d0ee33b336cb2a0c439c58190ebd2e42f4f0d94a2`.
- HTML preimage `dd75e9838873b7ac95ea32f54ff85a3d69f78ead2112becdf79a759e02192292`, postimage `90e51124a24bad008d413ba5f09994a71409f869b947cb864bc3d754161f1bd0`.
- Source edits preimage `5556eae675ede34c3b525024bf66ff93c84dc3c16d3a40e8abaf36d82117f8a2`, postimage `02699a2c8fe76b74fe9eeab155d63a47ea52afda7d0f235e74890a7faa27cdde`.

## Evidence

The original R291 package lacked the form (browser red `20261230T014322443Z-73872-q85ag3`). Real Chromium on virtual `🗑️generated/station-ui-f`, with the existing extrusion browser regression, passed 12 tests and 48 assertions (`20261230T015855845Z-20021-nktf16`). Strict checking passed (`20261230T015814872Z-18304-wcna37`).

The browser evidence covers actual range edit and refreshed pixels; Undo/Redo and byte-exact original and edited source; independent WebIFC 0.0.81 reopening the actual downloaded file and resolving stations and mesh; mapped/shared refusal; retained drafts through reinspection and unrelated material/property creation; invalid and no-op ranges; dirty unload; and keyboard inspection at 390px. A real Chromium en-US context typed German `1,5`, switched application language before Apply, and exported 1.5. This is Chromium evidence, not a Firefox locale claim.

Earlier red tests exposed loss of dirty station input after material publication (`20261230T014813649Z-88637-kpevyh`) and repeated inspection (`20261230T015106393Z-97103-x7yaj5`); the frozen candidate preserves both, including incomplete numeric input. Structural Undo/Redo also verifies renewed preview when the owner cache is absent.

The owner and source-splice evidence are separately maintained by their author. Promotion must compose and authenticate all four source changes against current ordinary preimages; no ordinary file was changed by this candidate.

## Stock Firefox R294

Stock Firefox 162.0.1 passed the ticket-only BiDi station edit, DE-to-EN switch, exact native export, Undo export, and Redo export on authenticated `r294-auth`, manifest SHA-256 `53ea7c672ae68e222af4b0dc74347cd2c39b8b58c5a41af376eddf91e0deaab3`; receipt `20261230T020246412Z-31377-twr0er`. Fixture SHA-256 `9a1c3385bea4f85cb005a2b6857429f73427153a564222ea022e12ecc8944097`, edited SHA-256 `e0f5c46bdaea3a9bac5767370a7bc2c84e8c78b97120fa51cb9a934aafa46edd`. The independent case is `ifc-firefox-station-edit.mjs` with `ifc-firefox-station-run.ts`. This test enters integer values programmatically and does not establish physical comma-entry behavior in Firefox.
