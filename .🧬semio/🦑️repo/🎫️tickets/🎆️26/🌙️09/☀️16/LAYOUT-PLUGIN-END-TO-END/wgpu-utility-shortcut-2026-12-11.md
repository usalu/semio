# WGPU Utility Shortcut

Layout declares an explicit app keybinding h → setActiveUtility with utilityId pan in its component manifest. WGPU previously routed this as an ordinary window action, where it had no owner. The WGPU keybinding dispatcher now scopes that framework action to the focused mounted window and sends it through the existing activation funnel. The added unit case covers instance selection, stale or absent focus, and preservation of utilityId while adding windowId.

React currently routes the same descriptor through ordinary action ownership as well; its utility definition keys are not used in utility node construction. The WGPU change does not add held-key semantics. Native compilation and execution remain unverified due to the available disk constraint; the mounted probe is being pursued separately.

The keybinding branch additionally verifies the active controller, a nonempty utilityId, and membership in the focused mounted instance kind’s existing resolve_window_utilities roster. That roster deliberately includes unreferenced app utilities on every kind. The standalone wgpu-utility-scope-harness.rs copies the production resolver and selector and covers declared, undeclared, orphan, stale, missing-kind, missing-focus and empty-ID cases. Compilation was attempted through repo capacity run with 256 MB, but could not be admitted due to system memory pressure and was cancelled; the harness has not run. No direct-action behavior changed.

## Keyboard Terminal and Probe Verification

The pinned Rust compiler passed the isolated helper and resolver harness after a source-equality check against both production definitions (`20261211T013506114Z-60818-dfdnts`). It covers an explicitly referenced utility, a sibling that does not own it, an orphan utility, an unmounted window, an unknown window kind, missing focus, and missing or empty utility IDs.

WGPU suppresses auto-repeat on matched utility bindings. Escape now routes an active utility through the same guest activation call with an empty utility ID and the exact window. The previous shell-only mutation left the guest activation transition unobserved. The source regression failed before that change (`20261211T013550926Z-61638-315svi`) and passed after it (`20261211T013634583Z-65380-ufswda`). The pinned formatter parsed both changed keyboard files (`20261211T013634583Z-65379-deafc6`).

The current-publication Drawing readiness probe unfolds the selected Blueprint window's Utilities rail and focuses the browser canvas. It checks the exposed Pan toggle on that same active owner after keyboard activation, keyboard toggle-off, and Escape disarm. The browser journey remains unrun. The source and synthetic mirror fixture passed after adding keyboard toggle coverage (`20261211T013243906Z-54081-e0sa7t`).
