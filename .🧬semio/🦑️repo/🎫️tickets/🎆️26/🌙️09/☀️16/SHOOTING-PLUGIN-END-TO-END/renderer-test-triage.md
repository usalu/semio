# Renderer test triage (2026-12-25)

Paths are relative to `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine`.

## Task 1: `🧪️tests/🏁️operation-fault-settle/🟦️.ts` did not finish

- Cause: product regression. `🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts` had lost the two lines that handle an undo/redo reported stale at completion (present in `/Users/ueli/.rb/shooting`, file rewritten 25th 08:05). The live code sent the history verb a second time and waited for a settle that never came (test timeout 900 s, so it looked like a hang). Who removed the lines and why is unknown.
- Fix: the two lines are restored; the file is identical to the frozen copy. Test: 38 pass.

## Task 2: sample of 114 files

First pass: 92 passed, 11 failed, 11 refused by `test-file`. Now: 103 pass, 6 are helper modules and not suites, 5 still fail.

| File | Cause | State |
| --- | --- | --- |
| `🧪️tests/🔔️dropped-host-effects`, `🧪️tests/🧱️world3d-merged-chunks`, `ShellHost/🍞️transient-notice/🧪️tests/🟦️.tsx`, `ShellHost/🚑️guest-recovery/…/🔁️notice-retry`, `World3dHost/…/{🌘️ambient-occlusion,🎚️render-quality,🎯️tool-pick,🪟️surface-look}` | setup: in no Vitest include list, so never run | fixed (config), pass |
| `World3dHost/🫙️byte-file-source/🧪️tests` | setup: `node:test` is not a runner here | fixed (`bun:test`), pass |
| `ShellHost/🍞️transient-notice/🧪️tests/🧩️component` | outdated: expected `bg-background`, the tones use `bg-popover` | fixed, pass |
| `World3dHost/🧪️tests/🧩️component/🟦️.tsx` (2 tests) | outdated: fake pointer events lacked `intersections`, which the occlusion check reads | fixed, pass |
| `🧪️tests/🪟️chrome-frame-laws` (10 tests) | 5 outdated: `overlay="chip"` / `level="chip"` set `data-glass-chip` themselves | those 5 fixed |
| same file | product: `rounded*` / `shadow-*` classes in about 22 element sources | open (2 tests) |
| same file | `World3dHost/🟦️.tsx` has 1 chip marker, law wants 3 (file changed today 11:10, not touched) | open |
| same file | close guard and catalogue spotlight are glass `Surface` at dialog/menu level, not chips; law or product needs a decision | open (2 tests) |
| `World3dHost/🧪️tests/🧩️component/section-and-edges.test.ts` (3 tests) | imports `world3dSegmentPoints`, `world3dFaceHandles`, `world3dHitBehindSurface`, which exist in neither tree nor HEAD (`world3dComponentOccluded` looks like the third under another name) | open |
| `World3dHost/🧪️tests/📏️modelling` (1 test) | imports `world3dToneInkExpression`, which exists in neither tree nor HEAD | open |
| `IconRenderHost/🧪️tests/🤝️raster-agreement`, `📤️raster-export` | environment: Playwright Chromium 1248 is not installed | open, nothing downloaded |
| `🔸️framed-camera-puts-corner`, `🟠️scopes-suggestion-menu-ownership`, `🔶️renders-world-3d-empty`, `🔶️raycasts-z-0-ground`, `🔸️shares-live-world-selection`, `🟠️canvas-2d-surface-colors` | not suites: register helpers, run through their parent suite (parents pass) | nothing to do |

## Published Shooting site (frozen copy)

- Not affected by the task 1 regression.
- Carries the same `rounded*` / `shadow-*` classes checked here (cosmetic), including the retry button in `🖼️IconRenderHost/🟦️.tsx`; one (`📐️Canvas2dHost/📈️chart-readout`) is in the live tree only.
- The missing functions above are missing there too; user-visible effect not checked.

## Not checked

The rest of the 651 files; Rust tests; raster tests that need Chromium; typecheck; the site in a browser.
