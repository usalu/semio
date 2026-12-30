# Gesture and hovered window linkage

The document transfer keyboard funnel selects a running gesture from hovered, focused and mounted candidates. `gestureWindowV1` now finds the first candidate with a registered running probe; retirement of a probe immediately removes its authority. `hoveredWindowIdV1` reads the innermost hovered surface within the shell root. Empty or absent identifiers do not claim a window.

The existing app keybinding router is focused-window-only and does not accept a hovered window property; the unused extra argument was removed from its call. Gesture and history selection still use the hovered window where their existing callers require it. A neutral candidate fixture and jsdom hover test passed (2 tests, 7 assertions, run `20261227T054603509Z-1576-tff49e`). Full production link remains with the parent task.
