# Renderer and release route follow-up

The broader React renderer run passed 114 tests across four files under Vitest (`20261228T081244921Z-23809-ry4kyb`). It covers dialog and window search routing, contribution delivery, marquee cancellation, and the 2D keyboard cursor. The independent Three.js scene stage suite passed seven tests and 86 assertions under its declared Bun runner (`20261228T081244921Z-23808-ezpd6z`). Those assertions cover scene bounds and picking, instance animation and exact rest state, lights, cameras, and the narrow-viewport frustum. The ticket Vitest config now selects only Vitest suites. The initial combined invocation routed the Bun suite to the wrong runner (`20261228T081216055Z-22350-s4ob9f`).

The live busy-import notice now distinguishes imports from opens in English and German. See [the file-routing evidence](import-busy-notice-0813.md) for the existing fixture failure, the fix, and the 64 passing tests.

The [local-site route audit](bim-local-site-reuse-route-audit.md) confirms exact managed release component reuse is already supported. The route still needs managed graph admission and matching components. Its optional snapshot handles equivalent lockfiles for the selected component sources. Neither route has yielded a fresh packed site for browser acceptance. The Pages checkout has received no new build.
