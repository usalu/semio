# Settings toggle cannot close the panel in German

## Root cause
Shell defect, not a `seatLocale` artefact and not a label-keyed handler. The click handler works: a DOM `.click()` on `[id="framework.settings"]` closes the panel (open 39 -> 0, aria-pressed true -> false).
A real or forced pointer click never reached the button. The chrome-hosted bottom-right Settings dock draws its cap row with `width: max-content; min-width: 100%` (`chromeHostedPanelCapRowStyle`, chrome-safe-area), so a tab strip wider than the 300 px dock grows leftwards past the dock. German labels ("Einstellungen" is 108 px wide vs 82 px in English) make the strip 464 px, the active button spans x 1239..1347 while the dock starts at x 1300. The `window-chrome-stack` of `Panel` is `overflow-clip`, which clips painting and hit testing of the overhang: elementsFromPoint at x 1245..1299 returned the s-home-main window, only x >= 1299 hit the button. The probe/`clickUncovered` aim at the button centre (x 1293) which is in the clipped part; "ung" of "Einstellungen" was all a user could see. In English the centre (x 1316) lies inside the dock, so it worked.

## Fix
`🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖼️Panel/🟦️.tsx`: the open chrome-hosted Panel passes `overflow-visible` to its `WindowChrome` stack (`stackClassName={cn("w-full flex-1 min-h-0 bg-transparent", chromeHostedCapRowStyle && "overflow-visible")}`), honouring the documented intent that the chrome-hosted cap row may grow along the inline axis. All other stacks stay `overflow-clip`.

## Test
`🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧪️owned-locale-detector-retirement/🎨️shell-components-1/🟦️.tsx`: "Panel with tabBarHost="chrome" lets the cap row overflow its stack ...". Verified red without the fix (`expected 'relative flex min-w-0 flex-col overfl…' to match overflow-visible`), green with it.
Command (vitest, jsdom; `repo test-file` only runs this wrapper under plain bun without DOM, and `repo test @semio-tech/ui` failed with "Unknown canonical build owner"):
`bun --bun <vitest.mjs> run --config TK/vitest.settings-toggle.config.mjs -t "lets the cap row overflow"` -> exit 0 (1 passed). The ad-hoc config lacks the ResizeObserver polyfills of the real harness, so 76 other tests of that file fail in this config independent of the change (ReferenceError ResizeObserver etc.).

## Probe
`bun e2e-probe-settings.ts` after the fix: boot -> open=0 (the dock is closed after seating); clickUncovered -> open=5 aria-pressed=true; force click -> open=0 aria-pressed=false; Escape -> open=0. A normal Playwright click on the open button hits it (elementFromPoint at x+5 is inside the button; screenshot shows the full "Einstellungen" chip).
