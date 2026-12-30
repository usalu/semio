# Canvas context loss and restore

Draw's canvas session uses a 2D context, while WasmCanvas previously had no canvas context-loss or restore listeners. In a mounted two-canvas simulation, losing one canvas's context while it owned a touch drag left that pointer held; the other canvas could independently continue. The loss is now routed through the existing interruption path for that canvas only, and restore requests an immediate demand-frame repaint. A later pointer-up does not release the interrupted gesture twice. Noninteractive canvases also repaint after restore; unmounted canvases no longer respond.

The neutral two-canvas fixture is Ajv validated, and SQLite checks interruption/release counts. The focused case was red before the change (20261230T024332454Z-5906-bu416s). The complete renderer gesture-abort and pointer-identity mounted suites passed 13 tests (20261230T024429746Z-40879-79q9px).

The tests dispatch synthetic 2D context events; actual browser context loss, restore timing and device behavior were not exercised. This handles renderer-owned physical pointers; a keyboard-held session has no renderer pointer identity and was not addressed. No browser, heavyweight build, distribution or library/store code was changed.
