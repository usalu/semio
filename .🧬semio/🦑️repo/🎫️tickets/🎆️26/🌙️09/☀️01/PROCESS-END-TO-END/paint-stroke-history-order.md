# Paint stroke and history ordering

The mounted Paint2d test failed before the change (`20261228T162014820Z-48495-ffxjtm`): Undo ran while a raster stroke was held, before its commit. `PixelEditingOverlay` already registers its held stroke with `registerHeldReleaseSourceV1`, but only when passed `gestureRoot`. Paint2dHost was not passing that prop. It now forwards the existing shell scope `rootRef`, the same owner used by the shell history and snapshot barriers. No raster algorithm changed.

The existing neutral history fixture and React Testing Library mounted scenario now pass (`20261228T162219230Z-54609-iwd68j`, one targeted test; 75 skipped): it checks that neither Undo nor snapshot starts before release and that both wait for the pending stroke commit. No native build or full browser run was performed.
