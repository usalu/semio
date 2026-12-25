# 🔎️ Hotfix 1223f: second reading (uncompiled)

Verdict: **GO** (placement alone), with the two compile errors below fixed. Nothing was built or run.

## Fixed in `~/.frz/bim-1223f`

Both would have stopped a compile; patch regenerated against `~/.l/3f08/c/ab8fd3a47a13`.

| File | Error | Stops |
|---|---|---|
| `✏️editor/🧵️gestures/🦀️.rs` | `grounded` lacked its closing `}` | component build |
| `…/🪟️windows/🧊️world/🧪️tests/🔬️unit/🦀️.rs` | last test lacked its closing `}` | test build |

## Against the sealed root

- The five listed files differ from the root only by the placement fix; the fixture is new. The patch dry-runs clean on the root.
- Finding 73: `full-operation` files are identical to the root.
- Other BIM differences between 1223f and the root: `.DS_Store` files, the generated schema-document index `🏙️bim.json`, and the hub composition `🔣️.json` and descriptor. None belongs to the fix; none is listed, so the root's copies are built.
- `fix-cycle.sh` with `SOURCE=$HOME/.frz/bim-1223f` copies the listed files; `snapshot-take.ts` creates the new fixture folder.

## Compile reading

Checked against the root: `placement_of`, `SolidPlacement`, the `diff` and `storey-levels` dependencies of the window crate, the kit re-export of the window module, `World3dWorkingPlane::horizontal`, `Viewport3dOrbit`, map `get_mut` and `Index`, `Building` and `Site` fields, `Rig` and fixture helpers, test mounts.

## Transforms

`to_plan` is the exact inverse of `to_world` (rotate, translate, datum). Ground hits convert once, in `run`, `run_context` or `run_trail`; only for `Surface::World`, so plan and section windows are unchanged. The column eye converts the camera once. Preview marks and the working plane convert plan to world once. The section box test turns and lifts element extents once.

## Existing stored elements

Not moved and not reinterpreted.

- No schema, snapshot, mutation, diff, inference, import or export file is in the change.
- `grounded` is called only by the three gesture entry points, on live pointer input. Loading and replay apply stored mutations and never pass through them.
- `working_plane` and `preview_items` affect only the scene's ray plane and in-progress marks; element solids are placed as before.
- `shows` changes which elements a section box lets select all, copy, move or delete act on; it writes nothing.

Elements already drawn at the wrong place stay there until a user moves or deletes them.

## Limit, not changed

The 3D window converts by the building of the storey it draws on. With several buildings placed differently, a drag of an element of another building uses the wrong rotation.
