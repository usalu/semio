# Mobile accessibility audit

Observed on the local baseline at http://127.0.0.1:6067 using Chrome through Playwright, a 390 × 844 CSS pixel touch viewport, and software WebGPU. This was a light, read-only browser check; no drawing workflow was verified.

- Several primary controls have small touch targets: DE is 23 × 44 px, EN is 22 × 44 px, Editor and Viewer are 32 × 44 px, and the canvas tab is 62 × 16 px. Actions, Search, Utilities, Window Options, and menu entries are 24 px high. The proof-of-concept banner Details and Close controls are 20 px high. These dimensions make precise touch interaction harder.
- Opening Panel places the tab strip at y=44–88 while the proof-of-concept banner Details and Close controls occupy y=51–71, overlapping the tab strip. The banner may obscure and intercept controls under it.
- Opening Panel lays out tabs beyond the right edge; a Show more tabs control appears at x=366. The right edge of File or folder extends beneath this control. Later tabs are outside the viewport. The overflow affordance exists, but its complete touch and keyboard behavior was not verified.
- On initial load no drawing-tool controls were discoverable among visible buttons, despite the canvas prompt “Pick a tool and draw.” Actions opened selection commands only. More produced no visible change in the inspected DOM. This does not establish that drawing is impossible; the tool discovery path needs a focused manual check.
- The document width matched the 390 px viewport in the initial state, and Menu, Actions, and Panel opened on touch-sized emulation. The offline status transitioned to Ready to use offline during the check.

## Save-state duplication source audit

ShellHost/📋️panel-hosting/🔶️brand/🟦️.tsx constructs documentSaveState whenever browser documents are enabled, without status or following props. ShellHost/🟦️.tsx:506 appends browserSaveState when libraryBinding exists, passing librarySaveStatus and libraryFollowing. Both render the same shell-scoped document-library component; its authoritative state combines view and optional binding status (DocumentLibrary/🪝️shell/🟦️.tsx:796–806). The status-bearing instance is authoritative once bound; the unbound instance is needed before binding, including unstored/browser-unavailable failure.

Minimal safe deduplication: render one shared navbar item, using binding status and following when available and undefined otherwise; remove the separate brand insertion. Preserve browser-store gating and the existing component guard and view fallback, including before binding. Place the single item where mobile can reach it rather than in a zero-width shrinking slot. Verify both before binding and after binding, including write failure, follower and lost handover. BrowserSaveState exposes Take Over, Save and Open Copy conditionally; do not remove its sole reachable instance merely to eliminate the duplicate.

The save-state component directly supplies these recovery actions; this source pass did not establish equivalent mobile panel actions, so panel access must not be assumed as a substitute. No browser or build was run for this follow-up.

Packed preview 3 reproduced two polite live status nodes for the same saved drawing. A standalone Chromium check now requires exactly one. The shell renders a single save-status control, passes the browser binding status and following mode when available, and uses the existing view fallback beforehand. The shared save component passed all eight English and German JSDOM cases covering ordinary status and recovery actions. The real distribution retest is pending.
