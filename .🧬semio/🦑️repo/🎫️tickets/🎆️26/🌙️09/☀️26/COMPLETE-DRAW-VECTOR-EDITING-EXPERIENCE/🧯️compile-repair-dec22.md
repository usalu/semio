# Draw compile repair, Dec 22

## Error count per round
| Round | Log | Draw errors | Note |
| --- | --- | --- | --- |
| — | `install-5/6/7.log` | none reached | repo tool did not build (replica crates) |
| — | `check-all-1.log` (18:46) | none reached | 4 errors in `semio-framework-replica-engine-refresh` (`📮️publish/🦀️.rs:572-577`), then cancelled |
| — | `install-8.log` (18:56–) | none | succeeded |
| 1 | `check-1.log` (19:33–20:10) | 0 reached | 9 errors, all `semio-framework-pixels` `🧩️compositing/🗂️layers` (banded job missing from `compositing/🦀️.rs`); solved by the coordinator adopting g1-server's merged file |
| 2 | `check-2.log` (20:10–) | 0 reached (20:34) | 5 errors `VcsError::EditTooLarge` in `semio-plugin-composition-publication`, `semio-plugin-job`; variant saved mid-run at 20:31, no source fix |
| 3–9 | `check-3.log` … `check-9.log` (20:34–21:05) | 0 reached | half-arrived image-reference change from g1-m18 (missing `image-reference`, `blob` files; `MutationEnvelope.references`; spr/store history; `Blob*` exports), `ManuallyDrop` clone in the store (fixed by a02ae87126a883f95) |
| 10 | `check-10.log` (21:06–) | **6, first draw crates reached** | structure 1 (`remove-image-asset` paren), scene 5 (`✍️draft` duplicate imports, `🔤️text` polyline width); all fixed by reading; everything depending on structure or scene not yet checked |
| 11–12 | `check-11.log`, `check-12.log` (21:25–21:47) | 1 each | orphan impl in `scene-paint`; missing `DrawingTextPathPatch` import in `mutations` |
| 13 | `check-13.log` (21:48) | 8 | `editor-interaction`: clipboard import, `unit_factor` option, `HasStackLayout` import |
| 14 | `check-14.log` (21:50–21:55) | 28 | `host-digest` 1 (u8/u16); `editor-tool` 26 (crate self-references, private helpers, `PagedUtf8` as `&str`, borrow of `query`, missing `TextPath` arm, missing re-export); `drawing-read` 1 (borrow in SVG text import) |
| 17 | `check-17.log` (22:01) | 5 | `editor-tool` passed; `move_layer` in the wrong crate, viewer `Fault` import, export `options` moved |
| 18 | `check-18.log` | 1 | PDF writer or-pattern |
| 19 | `check-19.log` (22:10) | 9 | `editor`: commands not re-exported, context-menu id type, presence publication traits (now the cold preparation factory) |
| 20 | `check-20.log` (22:13–) | 0 so far at 22:40 | slowed by memory refusals in the compiler broker; fixes of round 19 not yet confirmed |

## Fixed by reading before the first round
- Test dependency `…-drawing-editor-interaction` added to the scene tests package.
- Missing fields: `PreparedSceneNode.crop`, `ImportImage.x/y`, `TextEditInput.refused`.
- `project_scene` calls in the view unit test lacked the `options` argument (4 sites).
- Guide-events TS test imported `🏷️metadata` one level too high.
- Publication-authority fixture lacked `presence` on the gesture routes.
- Removed two never-compiled duplicates: `edit-selection/🗂️stack/🗺️selection` and the Rust under `🧱️canvas2d-layers`.

## Lib check status (22:40)
Draw crates passed up to `editor-commands-2`; `editor` and its dependents unconfirmed. Test targets have not been checked at all.

## Open
| Item | Owner |
| --- | --- |
| Guide feature not mounted (schema, 4 mutations, command, panel section) | author |
| 8 new geometry modules not mounted (`⚓️anchor-alignment` … `🧩️face-picking`) | author |
| Raster cache cluster unmounted since Dec 20 (`visible-raster-roots`, `raster-session`, `raster-cache`, …) | decision |
| `menu_bar` mount and shortcut catalogue not found in the sources | author |
