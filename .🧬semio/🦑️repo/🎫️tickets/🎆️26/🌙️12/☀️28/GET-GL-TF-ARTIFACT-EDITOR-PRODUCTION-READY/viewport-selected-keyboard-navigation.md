# Selected-object keyboard navigation

Source audit, 2026-12-30; no browser reproduction or product change. In the React world viewport, keyboard orbit and pan are unavailable while an interactive object is selected. `🌐️World3dHost/🟦️.tsx:507–519` captures unbound arrows and Shift+arrows to translate the selection and stops propagation; the camera handler at lines 527–536 therefore never receives them. `⌨️keyboard/🟦️.ts` assigns orbit to arrows and pan to Shift+arrows, with +/- for zoom. Escape can clear selection, but preserving the selected object while orbiting or panning has no equivalent key in this handler. An exploratory arrow can instead change geometry. The viewport advertises the arrows through `aria-keyshortcuts` without the state-dependent distinction.

This is the mounted world path: `🪢️ElementHosts/🟦️.ts:47` registers `World3dHost` for `world-3d`. The ticket’s `viewport-nudge-arbitration.md` records a mounted selected-instance test asserting an arrow translates and an unselected arrow changes camera; `🌐️World3dHost/🧪️tests/keyboard.test.ts` covers target ordering, while `🧫️fixtures/🧭️keyboard-camera.json` covers camera calculations. These do not provide a selected-object camera route.

A separate discoverable camera chord or accessible control, with localized state-aware instructions, should preserve selection and avoid transform dispatch. A mounted regression should assert orbit and pan while selection remains unchanged, and retain the existing nudge and shortcut ownership cases.

## Implementation and verification

Alt+arrows orbit and Alt+Shift+arrows pan with an object selected. The viewport respects application shortcuts, leaves selection and transforms intact, and exposes the new chords with English and German screen-reader instructions.

All 32 mounted viewport tests passed, including three language-neutral keyboard ownership cases. Three.js independently calculated the expected camera positions and targets. Five additional focused camera and nudge checks passed. The packed Playwright scenario checks camera movement with a selected node and compares GLB exports before and after navigation. That scenario is pending a fresh Pages bundle.
