# WFC Prepared Completion Reuse

The existing prepared completion reader verifies the exact cut, selected singleton plan and factory roster, retained model, descriptor emitter pin, browser receipt and files, and rechecks the held artifact group around activation. All five WFC playground variants are declared in the same WFC component manifest.

The standard WFC held request does not select a prepared descriptor emitter: the closed `descriptorEmitterPreparedSelectionV1` policy omits the WFC variants. Consequently the parent’s `selectedEmitterPin` is undefined; the component driver builds its fresh emitter later. Reusing the BIM branch without preparing and authenticating that pin would be unreachable or would weaken emitter matching. Extending prepared emitter selection and held proof, including their language-agnostic fixtures and independent oracle, is a broader change. The normal cold driver remains in place.

The observed warm launch still re-enters the component driver and its 1,029-unit native build graph, including a 912-unit source-admission pass, even when the singleton browser completion is already available. Queue, source admission and per-unit verification therefore remain on each variant’s critical path; no reliable total time is claimed because managed capacity and ongoing work vary.

## Implemented held reuse

The emitter prepared-selection policy now covers the five WFC layouts and retains explicit-pin verification. The held proof consumes the same request selection as the launcher. Ordinary retained React prototype launch tries the existing verified singleton completion only when both boot and full closures are exactly `wfc`, using the actual parent-selected emitter. A miss continues through the normal native driver; ownership failures propagate. BIM retains its existing explicit-emitter gate. The existing completion reader treats a mismatched pin as a cache miss, not as permission to use mismatched output.

Focused repo light runs passed: emitter and reusable reader `20261217T094336254Z-14476-xpxl09` (5 tests), WFC routing with independent SQLite oracle `20261217T094405295Z-14983-fiif37` (1 test), and held proof plus exact replay `20261217T094456632Z-15983-i4dxza` (8 tests). No native build or browser launch was started for this change.
