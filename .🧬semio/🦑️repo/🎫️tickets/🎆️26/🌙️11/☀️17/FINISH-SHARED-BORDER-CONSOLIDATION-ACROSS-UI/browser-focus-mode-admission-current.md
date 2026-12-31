# Browser focus and mode admission

Dock-window focus and command-form reveal now use the same nearest-shell DOM query. Shells embedded inside a parent can reuse window IDs and command addresses. An outer-shell request selects its own matching control even when the embedded shell appears earlier in DOM order.

Two mounted regressions reproduced focus on an embedded renderer and scrolling its command form. The production AgentBridge port test now mounts an owned dock body and asserts the resulting focus. The browser mode action returns its admission result to the artifact route. A missing workspace is refused, while an already active mode succeeds without advancing its workspace generation.

Seven canonical React suites passed 279 tests, and eight selected TypeScript roots reported zero diagnostics. The mode admission roots and artifact route tests also typechecked. The independent React AgentBridge suite passed 26 tests.

The row-edit keyboard route uses the same shell boundary for tab origin, target lookup and captured rows. The regression reproduced an embedded panel row taking on the outer editor’s dock address. The seven-suite run stayed green after the fix, and five row and dock TypeScript roots reported zero diagnostics.
