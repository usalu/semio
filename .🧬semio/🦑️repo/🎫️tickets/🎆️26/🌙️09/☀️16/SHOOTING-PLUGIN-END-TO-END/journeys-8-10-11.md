# 🧭️ Journeys 8, 10, 11 (2026-12-29)

| Journey | Finding | Wrong side | Fix | State |
| --- | --- | --- | --- | --- |
| 8 | At 390 px the guest dies about 4 s after boot: the document-library thumbnail asks `photos:out`, which rasterizes SVG (native host only); the re-created actor stays at "Loading document: 0 of 1", so the import tap opens no file chooser | app | Framework (other worker): a `MediaError` answers as a fault, the instance lives. Here: a refused export is neither retried nor logged | Needs the next component build, then rerun |
| 8 | "-4 buttons without an accessible name": two counts taken at different times | journey | One query for buttons with an empty accessible name | Done |
| 10 | The utility bar is open at start, and a lone tool group (`Transform`) stayed a collapsed picker; the wgpu twin and the earlier React shell show Move, Rotate, Scale directly | app | `utilityBarNode` unwraps every category bucket | Passes |
| 10 | `orbit()` compared `elementFromPoint` with a canvas that has `pointer-events: none`, so it always dragged from the middle and pulled the scale handle (model 111x) | journey | Check against the scene host | Passes |
| 11 | `data-fit-json` never existed on the 3D host | journey | Measure the model outlines in the viewer's 3D view | Passes this step |
| 11 | The shot chooser is two named checkboxes in the `Shot` group of Window Options, outside the window element | journey | Open the group, find each shot by name, choose the other one, expect its drawing | Passes this step |
| 11 | An orbit that ends over a floating pane is drawn but not published; after viewer and back the editor shows a third pose | app (3D camera) | Reported to the camera worker | Open |

Also seen, not changed: the viewer logs dropped `setCamera` (`reportShotViewport`/`reportCamera` in `World3dHost/🧭️fit-and-presence/🔸️meshes-ref` ignore `World3dCameraSyncContext`) and dropped `setHover`.
