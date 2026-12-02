# GIS Runtime Path Audit (2026-12-01)

Static inspection only; no build or browser run. No new runtime defect established.

- Normal shell role selection is exercised by ☀️20/GIS-TERRAIN-AND-OVERLAYS-END-TO-END/verify-s-shell-terrain.mjs:299-312. The optional --roles path in verify-terrain-exchange-browser.mjs:533-555 checks features, history, and raster survive viewer/editor switching. Neither is a recorded pass on the current component.
- Overlay archive reopen has a mounted regression in gisterrain/.../✏️editor/🧪️tests/🧩️mounted/📦️archive/🦀️.rs:15 and browser exchange --archive. The documented load fault handling and tagged mutation frames need live verification against the same freshly built component.
- The wasm Measures trap remains without a proven root cause as recorded in gap4-fixes-2026-11-29.md. Separate body and section refresh does not establish that Measures projection succeeds.
- No separate tile-to-terrain-overlay opening acceptance was established by this inspection. The role and exchange scripts alone do not prove that flow; exercise it in the active browser lane.
