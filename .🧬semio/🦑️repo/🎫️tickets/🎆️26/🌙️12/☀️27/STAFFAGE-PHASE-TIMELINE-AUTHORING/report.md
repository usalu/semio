# Phase authoring audit and verification

Adding multiple phases previously gave each the 50% boundary. Playback resolves duplicate boundaries to the last phase, so the earlier authored phase could disappear silently. Each addition now chooses the free hundredth with the greatest distance from existing boundaries and the path ends. Editing rejects collisions. An actor's timeline row shows accessible, bilingual phase boundary sliders, movable by pointer or keyboard; crossing a boundary reorders the clips in playback. The existing per-phase clip selectors and numeric positions remain available.

The language-agnostic scenario is in `🎬️route-phases/🥒️.feature`. Focused route and full-page React interaction tests passed: 12 tests. The route test compares the reordered planar query to the composed 3D animation using Three-backed sampling. The ticket's Playwright script exercised adding two phases and moving a boundary by keyboard and pointer in a real Chromium prototype.

The path model admits only 99 distinct hundredths through these controls; the add button disables once those are occupied. Figures still use the existing shared phase and route timing rules, and the 3D export pipeline was not changed.
