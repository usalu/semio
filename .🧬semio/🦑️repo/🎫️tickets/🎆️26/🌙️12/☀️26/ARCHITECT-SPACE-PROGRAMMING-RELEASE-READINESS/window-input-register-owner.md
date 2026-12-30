# Window input register owner

`Paint2dHost` imported `useWindowInputRegisterV1` but its `scene-host-contract` owner did not export it. The hook now reads the existing `WindowActiveUtilityContext` and returns it only for the exact surface ID, matching the sibling window utility hooks. The Shell-owned tool reader now uses the same real register-change and active-input settlement subscriptions already used by the utility reader; this lets a held Paint input wake when its tool register changes or settles.

The focused mounted React test passed (receipt `20261228T143833270Z-98476-68fxk1`), covering mismatched and matching surface IDs, tool value changes, pending state and settlement. Independent SQLite identity checks passed (`20261228T143922878Z-1172-wz4941`), and the existing utility-source and viewport DOM tests passed 3 tests (`20261228T143900486Z-99714-xf1y86`). The real Shell import moved past this hook but encountered the separately owned missing `celebrateWorldInstances` export (`20261228T143833329Z-98475-zl03t7`); Shell is not yet claimed linkable. No native build or sealed capture was changed.

After the separate World3d owner landed, the real Shell import moved further and stopped at the separately owned missing `keepByteFileV1` export (receipt `20261228T144006239Z-3213-6pb1zk`). Its existing worker is restoring the actual staging custody handoff; Shell linkage remains unverified.

After the separate World3d and byte-file owners landed, the real FrameworkOsShell import/linkage smoke passed all 3 tests and 4 assertions (`20261228T144127010Z-6698-dzxo04`). This does not claim a browser boot.
