# IFC4.3 local placement editing

The geometry inspector shows parent-relative X, Y and Z in model units when an occurrence owns its three-dimensional local placement. Shared local placements, children and attached elements prevent this edit. When the location point or axis is used elsewhere, the editor copies the shared definition and redirects the selected occurrence in a single transaction. The IFC axis directions and parent identity are unchanged. Geometry publishes only after a successful preview. The edit participates in the local draft's undo and redo history.

The acceptance vector has a 90°-rotated IFC parent and a second stationary wall. Moving the first wall by local (2.5, −1.25, 0.75) translates it by IFC world (1.25, 2.5, 0.75). The source fixture retains an independently formatted precision argument. The browser comparison requires every source byte outside the edited tuple to match.

- Frozen r38 lacks the placement fields (`20261227T073548565Z-50911-nxbc9c`). The earlier implementation's canonical export normalized the original STEP precision token (`20261227T073621850Z-54424-mwz6wb)).
- Frozen r40 passes the browser position, byte fidelity, undo, redo, draft restart and dependent-placement cases. Together with the ownership, source-patch and extrusion checks, verification passed 11 tests and 59 assertions (`20261227T073717302Z-61465-8bvehc)). Strict TypeScript passed (`20261227T073700080Z-59282-nm41nd`).
- Independent WebIFC 0.0.81 found only #17 changed among 24 records, measured the expected translation on all 34 selected product vertices and found the stationary wall unchanged (`20261227T073731741Z-63394-qrrbii`).

Source retention reuses the admitted mutation history and STEP reader. The lexical splice covers text, scalar numeric values and three-component coordinate tuples. Structural edits and other unsupported replacement shapes use the canonical IFC writer.

The demo wall shares its axis with the project context and extrusion. Frozen r44 refused that placement (`20261227T074807300Z-94407-5kkacd`). The copy transaction passed seven tests and 45 assertions in `20261227T074932979Z-98605-hpcrh2`. WebIFC confirmed #9 redirects to the newly copied point and axis #17 and #18, #4 remains the context and extrusion axis, and all 34 wall vertices move exactly 3.5 m along X (`20261227T075059951Z-3396-046xfk`).
