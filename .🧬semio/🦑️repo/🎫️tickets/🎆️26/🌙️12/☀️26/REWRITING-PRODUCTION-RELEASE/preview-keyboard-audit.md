# Preview keyboard and screen-reader audit

Source audit, 2026-12-27. No browser, assistive technology or build was launched. Existing preview.md and 🧪️browser-smoke.md were read first. The latter already documents macOS WebKit’s Option+Tab policy; that browser setting is not an application defect.

## Screen-reader feedback after scrubbing needs verification

In both English and German, the previous and next step controls are named buttons, but the selected step and property changes are separate ordinary text nodes. The canvas code emits the step at 🧱️canvases/🦀️.rs:343 and the status and property summaries at lines 359–363. The shared line helper at 🖌️ui/🦀️.rs:118–119 creates an ordinary text node with no live-status semantics; the button labels do not include the current step. A screen-reader user activating a scrub control therefore has no explicit announcement of the changed step or property summary while focus remains on the button. The information can still be read by navigating to the text; this inspection does not establish a total editing blocker or a tested screen-reader failure.

Minimal repair if a real assistive-technology test confirms the behavior: expose a stable, localized polite status for the current step and relevant changed summaries, updating it on scrub without moving focus. Verify both locales with keyboard and a screen reader, including step zero and forward, and avoid announcing unrelated polling updates.

## Scope and limitations

Source review found localized names for previous, next, latest, apply and unfinished-apply controls. The current source disables previous at zero and next at the end, but whether focus is retained or restored depends on the renderer and browser and was not tested; no defect is asserted. The existing candidate smoke checks graph marks and step-zero Apply, and the previous Pages baseline passed keyboard Enter for Apply. These results do not prove the latest candidate’s screen-reader behavior. No other substantial reproducible keyboard blocker was established from source alone.
