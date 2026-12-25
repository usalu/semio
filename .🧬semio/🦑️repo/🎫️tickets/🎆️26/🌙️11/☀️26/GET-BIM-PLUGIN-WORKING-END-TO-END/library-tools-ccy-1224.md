# 🛍️ Typed create commands that depended on the Library alone (`~/.frz/ccy`, 2026-12-24)

**Written, not compiled.** No cargo, no TypeScript. Ran: `rustfmt --check` (no parse error) on the starter, its test and the frame tool; the starter fixture parses as JSON. No third-party oracle applies (no library models this authoring step).

## Affected

| Create | Where it failed with no type | Now |
| --- | --- | --- |
| Component (family) | tool refused (`bim.tool.family-missing`); Create Entity refused (`component-family-missing`) | both bring a default material, family and family solid in the same undo step; only placeable families count |
| Curtain wall door panel (curtain panel tool, Shift+click) | tool refused (`bim.tool.type-missing`); no type choice | brings a default door type in the same undo step; Tool Options now offers the door type |

## Reported, but already covered

**Foundation**: the foundation tool (menu, Shift+4) has tool options and already brings the default foundation type through the starter. `site/acceptance-ccx.md` (`foundation` row and the note under it) is outdated on this: the type need not be added in the Library first. The Create Entity choice list still omits library kinds, types of walls and doors included. A law was added.

Not affected (the starter brings the type): wall, arc wall, curtain wall, column, beam, arc beam, slab, slab from walls, ceiling, ceiling from space, roof, window, door.

Menu, keyboard and EN/DE labels already existed for all three tools.

## Also fixed

Create Entity of a `*-type` on a model without materials brought two materials; it now brings one.

## Changes

Under `✏️editor`: `📮️dispatch-context/🌱️starter` (takes the viewer's labels, to name the default solid), `🧵️gestures/🦀️.rs` (two small replacements beside the 3D picking merge), `🧵️gestures/🏗️frame`, `🎛️chrome/🧰️tool-options` (group `curtain-cell`), `🎮️commands/🏗️create-entity`, `🎮️commands/🔭️create-view` (signature only). No new crate or dependency.

## Laws

- Component and foundation: mounted-app laws in `🧵️gestures/🧪️tests/🧷️app` (one click in an empty model, one undo).
- Curtain door panel: law in `🧵️gestures/🏗️frame/🧪️tests`.
- Starter fixture: family (EN), foundation type (DE), door type (DE), material (EN).
- Tool group count 15 → 16.

## Open (material, not a type; unchanged)

Railing, ramp, wall sweep and building pad still refuse in a model without any material.

## Second reading and completion (2026-12-24)

**Written, not compiled.** `rustfmt --check` on the starter, the Create Entity command and the app laws reported no line containing `error`.

- Reading of the work above (signatures, crate dependencies, imports, one row per step, no second default): no defect found.
- Closes the "Open" item: `starter::made_of` names the four element kinds that are made of a material themselves. The gesture step (utility of the same name; also while hovering, so the sweep ghost is valid) and Create Entity both use it, so the default material arrives in the same edit and only when the model has none.
- Laws: one per tool in `🧵️gestures/🧪️tests/🧷️app` (demo model with its materials removed, one edit, one undo). They rely on such a document loading despite its dangling material references; this is unverified.
- No law goes through Create Entity for these four.
- Still open: a terrain (Create Entity only) refuses without a material, so a building pad on a model with no material and no terrain cannot be started.

## Terrain and the last pass (2026-12-24, written, not compiled)

- Terrain now takes the default material through `starter::made_of` and its container is the site (it was treated as a storey element, so it would have brought a building and a floor). This closes the "Still open" line above.
- The pass over every create function also found: a family solid without a material, and dimension, tag, text note and leader without an annotation style, refused in Create Entity. All use `made_of` now; a style brings no material.
- Laws: Create Entity of a terrain and of a dimension in an empty model, one undo each.
- Remaining refusals on an empty model are for a missing host or other record (wall, curtain wall, view, sheet, revision, load case, option group, member), not a material or type.
