# Missing `page` argument field of set-page-label and set-named-destination

## Cause
Harness, not product. The `page` field is rendered correctly (served descriptor and DOM checked:
`command.<owner>.set-page-label.arg.page(.input)` exists once the form is expanded).
`set-page-label` and `set-named-destination` sit in the lower half of the 79-row "Document"
command list of the footer Command panel. `clickCommandRow` -> `clickUncovered` computed the
cover check before the row was scrolled into view, then `click({ force: true })` made Playwright
scroll the row only to the scroll-container edge (row y 941-965). The footer tab strip overlays that edge,
so the forced click landed on the "Artifact" tab (`elementFromPoint` = `SPAN` "Artifact"). The panel switched
to the Artifact tab, the form never expanded, and `act` waited 30 s for `...set-page-label.arg.page`.
Rows near the top of the list (set-page-rotation, set-page-size, ...) never hit the strip, so most commands passed.
The command-registry code and the stdio-pdf descriptors are unchanged and correct.

## Fix
`clickUncovered` (`🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🟦️.ts`) now centres the row
(`scrollIntoView({block:"center"})`) before measuring cover and clicking.

## Evidence
- Probe: clicking set-page-label after scrollIntoViewIfNeeded: `row 941-965 top=SPAN#|Artifact`; result DOM only `os.open-artifact-with-*`.
- Before: `sweep-content.ts props-en` FAIL at set-page-label (reproduced on a live host).
- After: props-en passes completely (set-page-label, set-page-extra, save/oracle/reopen, no console faults).
- set-named-destination (sweep-document docA) uses the same click path; not re-run (long suite).

## Clipboard `anchor`
Not explained by this cause: `action.paste.arg.anchor.input` is an action-pane id, not a command-panel row click.

## No unit test
The change lives in a Playwright helper; the acceptance step props-en is its test. No product code changed.

## Product check: footer Command list under the tab strip (2026-12-07)
Verdict: real product bug for scroll-into-view, not for rest/max scroll.
- Layout (live, 1600x1000, Document list): the list scroller (`panel-content > panel-body-stack > scroll-area`) spans 29-1000 and the footer tab strip (category row 942-971 plus the Command cap 971-1000) overlays its last 58 px (`WindowChrome` caps are absolute overlays by design). The viewport child has `padding-block-end: var(--window-frame-bottom-clearance)` = 58 px, so at rest and at maximum scroll the last row ends at y=942, exactly at the strip top: fully visible and clickable (`elementFromPoint` on the last row = the row).
- Gap: the scroller had `scroll-padding-block-end: auto`. Anything that scrolls a row into view with "nearest" semantics (keyboard focus on a row, `scrollIntoView`, find, Playwright) stops at the scroller edge y=1000 and leaves the row under the strip (the 941-965 row that hit the "Artifact" tab). That is a focus-obscured failure for keyboard users (WCAG 2.4.11), so the harness centring was not the only fix needed.
- Fix: `🧰️framework/🔨️modules/🖱️ui/🎨️styling/🖌️ui/🎨️.css` (region FrameContentFlow) sets `scroll-padding-block-end: var(--window-frame-bottom-clearance, 0px)` on the panel-content scroll areas, the same clearance the viewport already pads with. Top clearance is already covered by the existing `scroll-padding-top: var(--window-content-dead-line)` class.
- Test: `🧰️framework/🔨️modules/🖱️ui/🎨️styling/🧪️tests/🧩️suite/🎨️styling-resolve/🟦️.ts` new case "keeps scrolled-into-view rows of a panel clear of the tab strip it scrolls under" (bun test, CSS contract in the existing regex style); passes. The file's unrelated `::selection` case fails independently of this change.
- Live check after the fix (`probe-footer-cover.ts cover`, host 6284): scroller `scrollPaddingBottom` 58px (was auto); `scrollIntoView({block:"nearest"})` of an off-screen row ends with row bottom 942 = strip top 942 (clear); last row at max scroll still clickable.
- Probe: `probe-footer-cover.ts` (ticket folder). Note for harnesses: `clickCommandRow` can close an already open Command panel when the category tabs are not yet rendered; under memory pressure retry.

## Document sweep rerun (host 6284, 2026-12-07)
`sweep-document.ts docA-en docA-de` against an own host (`S_OS_PORT=6284`, `PDF_PANE_URL=http://127.0.0.1:6284/`, run from the workspace root; fixtures regenerated with `document-fixture.py` into `🗑️generated/fixtures`): all PASS, 0 FAIL, including `set-named-destination` and `remove-named-destination` in en and de (33 cases, all-undone/all-redone/second-generation oracles, reopen), run with the scroll-padding fix live. No further failures, no harness drift beyond the earlier `clickUncovered` centring.
Notes: S_DATA_DIR and SEMIO_VITE_CACHE_DIRECTORY must live inside the products cache partition (`.cache/b/p/m/<name>/`, absolute, <= 256 chars), not under the ticket folder: vite refuses other paths ("Canonical bounded Vite compiler cache path required"). Under memory pressure (free pages ~100 MB) headless Chromium is killed mid-run ("browser disconnected"); rerun when memory is free, and never run two browser sessions at once on this 16 GB host.
Cleanup: host 6284 stopped and its cache dir, sweep logs and probe output deleted. The stray ticket dev host on port 49217 (pid 85651, `serve-pdf-native.ts`, started 09:32, parent init, 5 h old) was killed; the 14:39 host (pid 15611, port 6283) belongs to a running agent and was left alone.
