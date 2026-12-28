# 3D opening surface targeting

BIM window, door and opening utilities now request a scene surface; wall and other tools retain the working plane. The renderer picks the nearest visible triangle, respects section clipping, leaves pointer-axis gestures unchanged and retains working-plane units per pixel. The geometry is independent of BIM. Preview, selection schema and neutral vectors carry the opt-in. The native app regression checks the window and door flags and the wall exclusion.

The 12 perspective and orthographic fixture cases passed (receipt 20261226T185300784Z-42170-wbupo8); the independent Python vector oracle exited 0 (20261226T185641982Z-63134-vol13i). World3dHost bundled with the change (20261226T185628452Z-61707-nlgm1y). The Rust app test and browser repros have not run.

A bounded Bun stress probe, `wall-face-pick-bench.ts`, measured five warm picks of one 100,000-triangle intersected mesh at 2.44–2.57 ms (20261226T185726586Z-68359-q0yaq8). It is not browser frame timing or a large multi-object workload. Surface picking is synchronous per pointer event and has no cancellation; cached mesh boxes reject misses and the dispatcher coalesces messages after picking. Larger scenes need browser measurement and, if needed, an incremental or indexed picker.

The existing engagement-pointer suite requires Vitest and jsdom. An attempted Bun runner invocation failed before its assertions because `vi.stubGlobal`, `document`, and `DOMRect` were unavailable (receipt 20261226T185809142Z-72896-wobxcc); this does not verify or disprove behavior. Run the suite through the repository-managed Vitest route.

The coordinator ran the correct managed Vitest/jsdom route: all 19 engagement-pointer tests passed (20261226T185906418Z-79094-uw5kb9). The World3dHost entry also bundled after the final pointer-axis short circuit (20261226T185909236Z-79457-zuzsev). Native app regression and browser repros remain pending.
