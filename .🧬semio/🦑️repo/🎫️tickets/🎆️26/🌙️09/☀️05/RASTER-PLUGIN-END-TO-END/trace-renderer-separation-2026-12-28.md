# Tool-run trace renderer separation

The shared record store, cursor publication/projection, provisional context, styling constants and React hooks now live in `🧱️elements/⏯️tool-run-trace/🟦️.tsx`. The former World3d trace module retains Three-specific instancing, layer and provisional outline; it imports shared state from the canonical module and does not re-export it. The same store and context instances remain shared across 2D and 3D.

Direct dependencies on the Three-backed trace module were removed from Canvas2d trace, Canvas2d text overlay, Board2d context-menu/drop, and ShellHost contributions-refresh. The WorldTerrain flight, World3d view fit, mesh palette, host, fit/presence, instance layers and lane consumers now import their neutral symbols directly; World3d consumers still import actual Three rendering from the original module. Existing 2D and 3D trace tests were updated to import the canonical shared owner. The import-graph regression checks the four 2D/Shell edges and that the new owner's direct imports exclude Three and World3d.

Validation:

- Before the split, existing neutral-fixture 2D, Board2d and Three instancing suites passed 11 tests (run 20261228T131148948Z-29808-kdfmhn). Afterward the same suites passed 11 tests (20261228T131344372Z-43224-43l689); Three's matrix and instancing behavior provides an independent oracle.
- The new owner/import graph test failed before the owner existed (20261228T131217660Z-33031-381rm7) and passed 2 tests / 11 assertions afterward (20261228T131344370Z-43225-qz659p).
- The existing mounted Canvas2d drawing-surface test passed (20261228T131447288Z-50493-r531dv). The mounted World3d interaction suite could not collect: unrelated InkCanvasHost imports the absent `🚦️input-order/🖱️viewport/window-utility.ts`. This is not a successful mounted World3d validation; retry after that live module is restored.

This is a graph-separation prerequisite, not a measured reduction in bundle size or Vite peak. World3d remains reachable through other application/registry roots. No frozen bundle, browser or production build was changed or run. The two ticket-local Vitest configurations document exact focused suites.

The missing mounted-test dependency is an authored shared file. At 13:18 UTC the local renderer had the InkCanvas import but no `🚦️input-order/🖱️viewport` directory. The read-only fleet listing found `window-utility.ts` at 4,057 bytes on g1-m16 (20261228T131819660Z-74288-8wtrc1) and 1,666 bytes on g1-m21 (20261228T131819664Z-74289-p7aehu). Both list companion tests. The listings establish path availability and version divergence. The local mounted World3d check still requires the replicated implementation to run.
