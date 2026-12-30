# Tool-run trace split linkage

The shared `elements/⏯️tool-run-trace/🟦️.tsx` appeared during the live shared refactor and owns the trace store, cursor, motion and style exports. `World3dHost/⏯️tool-run-trace/🟦️.tsx` now imports those shared definitions and retains the 3D rendering implementation. Six production consumers and two related component-test imports that were still targeting the old combined World3d owner now target the shared owner directly; 3D-only consumers retain the World3d owner. No source was reconstructed and the Photos effect was not edited.

The actual current authored Remodel linkage rerun passed with 2,458 modules and zero problems. This checks static module resolution and exports; it is not a browser execution or a native release artifact.
