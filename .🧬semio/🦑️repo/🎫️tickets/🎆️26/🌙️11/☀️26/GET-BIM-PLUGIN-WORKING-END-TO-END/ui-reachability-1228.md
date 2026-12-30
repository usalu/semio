# BIM UI reachability, 28.12

Work tree `/Users/ueli/.sbct/next`.

1. Unreachable verbs: partly true. All were in ribbon categories and palette, none in a context menu. Added to plan, section and 3D menus: Walls submenu (attach base and detach included, disabled with reason without slab or cover), flip doors/windows, grid columns, copy to storeys (next, above, all), remove from group, enter/leave group, New View submenu. Underlay opacity and layer toggles in the window toolbar (topmost underlay); layer rows in properties. `renameEntity`: unchanged, the properties name field renames. `setCamera`, `importModel`: unchanged.
2. True. Keys: terrain point Alt+2, building pad Alt+3, scope box Alt+4, revision cloud Alt+5. Arming a tool in a window without it now says so (`bim.tool.window-unsupported`). A cloud goes on the shown plan view; a storey without one gets it in the same step (a sheet revision is still required).
3. False: "Duplicate Type" is in properties and the library row menu. Unchanged.
4. Mostly false: the English strings are details behind localized notices. A static scan found no editor fault code without a notice (the viewer has its own table). The completeness test now also scans `refuse("`.
5. True for commands: hide/halftone refused in 3D and had no menu rows. They now write to the view the 3D window follows; without one the rows are disabled with a reason.

Checks: `nchk.sh ui1` WASM exit 0 after all edits.

Tests: none ran (0 passed, 0 failed). New and extended tests (completeness, chrome, site drags, arm utility) are **not even compiled**. `ntest.sh` stops because `acadrust` (bim io dev-dependency) is not downloaded. My private-script run with a stub was killed (exit 143) during compile; scripts and stub deleted.

Unverified: all tests, behaviour in a running app, how hub/IFC import and export report codes and terrain error codes are shown.
