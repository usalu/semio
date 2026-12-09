# Clipboard Paste Cluster (r77 content suite)

## Cause
Harness drift, not a product regression. The PDF editor descriptor now declares `copy`, `cut` and `paste` as framework clipboard **commands** (`commands[]`, kind `clipboard`), not window actions. Their UI lives in the footer Command panel (`command.<owner>.paste.arg.anchor.input`, `command.<owner>.paste.arg.position.input.{x,y,z}`, `command-<owner>.paste-execute`). `sweep-content.ts` still used the old action ids (`action.paste.arg.anchor.input`, `action.paste.execute`), so both selectors never matched.

Second effect, confirmed with a DOM probe: after `copy` the Edit tab already shows the staged Paste form (anchor, position, execute). The `paste` row no longer exists then, so `press("paste")` returned `absent`, and its category-tab clicks closed the staged form.

There is no shared cause with the `set-page-label.arg.page` issue. The `anchor` input renders fine.

## Fix (harness only)
`sweep-content.ts`: added `pasteExecute`, `pasteAnchor`, `pastePosition` command-form selectors and `openPasteForm(pane)`, which reuses the staged form and presses the row only when none is staged. `clipboard()` and `pasteAtTopRight()` now use them. No product change, so no unit test.

## Evidence
Live dev host on port 6282, `bun sweep-content.ts <step>` with the r77 fixtures: clipboard-en, clipboard-de, clipboard-rectangle-en/de and clipboard-selection-en/de all pass. That includes the oracle, reopen and no-console-fault checks. The host is stopped and scratch removed.

## Files
- `sweep-content.ts` (edited)
- `run-clip.sh` (new helper for single steps)
