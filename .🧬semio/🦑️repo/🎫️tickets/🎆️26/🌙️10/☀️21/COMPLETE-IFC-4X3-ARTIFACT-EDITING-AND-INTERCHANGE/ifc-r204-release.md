# Standalone IFC Pages R204

Staged and independently byte-verified on December 29 at 15:57 UTC. Eight files total 6,494,132 bytes, inventory `d0833f4c457d35ae066cd2bc926c10ba5a8da2c38f2aa2182caf23d6934fbff7`. The user retains commit and push.

- The viewport downloads its drawn image as a transparent PNG at the canvas pixel dimensions. It keeps the visible geometry, selection, section and measurement marks. Chromium matched every decoded pixel to the canvas using pngjs, verified the filename and cancelled a pending encoder callback without a download. The subsequent native IFC download matched the sample exactly. The new control was missing in R203 `20261229T155213019Z-88565-0uygs1`. Exact R204 passed eight assertions `20261229T155526875Z-99369-0bqfr4`.
- Optional vertex snapping uses original IFC geometry vertices when they are visible and near the measurement pick. It is off by default and session-local. It operates in the filled view with surface edges off, and falls back to free measurement when the point is clipped, covered, textured, translucent or cannot be proven within the bounded scan. Chromium snapped two inset clicks to exact model corners 4 m apart and downloaded unchanged IFC `20261229T155612147Z-1063-x0dlg0`. Neutral and actual handler cases passed 12 checks and 36 assertions `20261229T155240337Z-89688-w8ury8`.
- The exact combined build passed four PNG, keyboard, large-preview and surface-edge browser checks with 31 assertions `20261229T155431633Z-95245-4luvcm`. Authenticated virtual build `20261229T155431640Z-95243-rix2gl`; guarded source install `20261229T155646511Z-1648-w2y48f`; ordinary build `20261229T155646589Z-1654-tclxqf`; strict TypeScript `20261229T155646595Z-1655-yw4i6j`; ordinary comparison `20261229T155654839Z-1803-uex10l`; stage `20261229T155700398Z-1955-f5t15l`; independent installed comparison `20261229T155700810Z-1969-j4mie0`.
- Exact R202 passed 98 managed Chromium checks and 906 assertions over 81 test files. [R202 evidence](ifc-r202-release.md)

The managed native component and authenticated shared IFC editing remain open.

Managed R204 Chromium batch passed 101 checks and 927 assertions across 84 files under `20261229T155809001Z-3360-v0m7gu`.

Exact R204 completed a native PNG download in system WebKit 605.1.15 at 366 × 414 pixels. The native PNG SHA-256 is `8445b3e20c832b6bab97e1c74487f99557f6db83257cbcbe2489f3cf9d984307` and its independently decoded RGBA SHA-256 is `08ebb8f65580ac5c15263053cc13cab0aab6cc45347d821ead15a2703feb8673`. Both matched browser data in receipt `20261229T160622424Z-38530-5xsgj6`. The first admitted request reached its combined queue and execution deadline shortly after admission. The admitted host retained the same execution timeout on retry.

Independent verification `20261229T162751751Z-9032-cn5hue` binds these checks to case fingerprint `b82221e894dbd3187f560e195ddcb689f8dcc440aee314abebe56f8949265b87`.
