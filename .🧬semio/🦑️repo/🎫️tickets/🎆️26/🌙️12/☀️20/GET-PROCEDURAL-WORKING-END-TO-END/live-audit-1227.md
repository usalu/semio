# Live audit of https://procedural.semio-tech.com, 27 Dec 18:41-19:25

Variant C (Pages commit 8b0db87). One headless Chromium 1440x900. A compile was running, so times are pessimistic. Swap stayed at 1.6-1.9 GB of 3 GB. The Pages folder was not written. Screenshots: `🗑️generated/live/`.

## 3. The red `command-unmeasurable` notice (proven)
The refused command is `flowEvalResolve` carrying a drawing-scene page deadline, window id and window kind `generation2d-preview`, sent as DispatchAction `delayMs:5000`. In 10 traced boots deadlines sent = refusals. Cause confirmed by the coordinator: the shell returned the deadline counters as floats.

## 1. Delivery
| Check | Result |
|---|---|
| 210 files of 🔣️site.json at the requested paths | works: all 200, types and sizes match |
| index.html, sw.js, 404.html, CNAME | works (`cache-control: max-age=600`) |
| Service worker | works: scope `/`, activated, controls the page |
| `/generation2d`, `/editors/x` | works: 404 status, own bilingual page with both editor links |
| `#/nonsense` | works: start page with "This address names no editor" |
| 404s or failed requests while using the editors | none seen apart from the two deliberate addresses |

Time to first drawing: 2D cold 46 s (shell 34 s), reload 14 s; 3D cold 49 s (shell 33 s), reload 21 s.

## 2. Functions
| Function | Result | Seen |
|---|---|---|
| 2D Demo, 3D Hexagonal Column | works | both draw; 3D keeps "Computing 7/8" |
| Other 2D examples (Gear, Arched Facade, Mounting Plate, Retro Sunset, Seal Badge, String Art) | fails | none drew. Stuck "Computing 5 of N" after 50 s, or guest panic `cold baseline publication: same insufficient grant repeated` (baseline-tick-sync-and-eval-json 🦀️.rs:164), "could not be opened: That app instance was restarted", "Editor could not be loaded", `OwnershipLimit: session retirement requires an admitted original queue slot`. Gear, Arched, Mounting, Seal, Sunset tried twice or more; String Art once |
| 3D Box Fillet | fails (twice) | "Computing 7/8", `WorkLimit: original geometry membership must finish before another baseline capture` |
| 3D Sphere Box Fuse, Mesh Workbench | fails (once each) | "extension failed to load or run (flow-extension-brep)" on the nodes |
| 3D Rectangle Extrude Volume | fails (once) | `InvariantViolated: original page allocation attempt is occupied` |
| 3D Torus cut, Face Sweep, Rectangle Wire, Box Shell | not tested | |
| Undo / redo (2D slider) | works | 30, 75, undo 30, redo 75 |
| Add node | works | Create > Add Widget > Execute, 4 to 5 widgets |
| Connect | works | wire Slider to outline Wid, preview stroke changed |
| Delete node | works | select, Delete: 5 to 4 |
| Save and reload (browser storage) | works | value 75, added node and wire survive; example box then reads "No example" |
| Export Document | works | `generation2d-…semio-archive`, 4 KB |
| Export Drawing (SVG) | fails (twice) | Execute gives no download and no message |
| Import Document | fails (once) | "Opened … as a new document", graph stays empty ("Computing 3 of 5" or "The graph cannot be shown"), preview "Empty canvas"; after a reload the previous document is back. Console: `Flow host is closed` |
| Import File (SVG/DXF), Hub, checkpoints, 3D editing | not tested | |
| German | works with gaps | menus, buttons, notices and example names translated; the refusal reason stays English, as do "Demo", "semio · Procedural 2D" and node names |

## Shell 43 (old modules), local, 19:25-19:45
- `site-shell43` as built does not open any editor ("not available in this trial", 5 of 5): bundle expects trialIdentity `8d4a2bc2-1fc1-4430-b548-4d498003417d`, 🔣️site.json says `eaf06d0c-…`. `site-s43fix` is the copy with that value corrected.
- 2D boots, deadlines/refusals: 3/0, 3/0, 2/0, 2/0, 3/0, 3/0, German 3/0; published C: 5/5, German 3/3.
- Against C (one run each): 2D, German and 2D to 3D switch work. 3D at 35 s had no column yet on either build. One console error only on 43, once, at the switch: `[flow] session close refused on window:generation2d-main Error: Flow bridge closed`.
- Slider, fit and own-zoom runs: not run (browser stopped for the compile's memory).

## Ready for the next browser slot
- `./matrix-run.sh <site> examples.mjs 🗑️generated/graft/<name>.jsonl 2d 3d`: every listed example, fresh profile each.
- `./matrix-run.sh 🗑️generated/site-s43flow import-diagnosis.mjs 🗑️generated/graft/import`: patch 47 in the bundle; errors, stored documents before and after reload, Export Drawing settled and after a node move.

## Verdict site-c-final5 against published C (28 Dec, about 00:15; compile running, times pessimistic)
| Point | Verdict | Numbers |
|---|---|---|
| 2D single slider drag | better | final5 3/3; final4 (same but the crash fix) 8/10, the 2 failures stuck "Computing 2 of 4" after a stale refusal; C 2/5 |
| 2D rapid drags | better | final5 1/1, final4 5/5; C 2/3 |
| 3D single drag | same | final4 drew 5/5 with the right value, red worker-continuation notice in 4; C 2/3 drawn, notice in 1; final5 1 ok, 1 void (value unchanged) |
| Click on two overlapping nodes | better | C empties the Flow window (localeCompare); final5 lists both. Picking from the list does not select the node |
| Add, connect, delete a node, reload | works | delete by direct click 5 to 4, kept after reload |
| Undo / redo | works | 30, 75, 30, 75 |
| Save + reload | same | drew; a reload can stick at "Computing" in both (final5 once, C once) |
| Upgrade from published, same profile | works | new script play-shell-Ltsc1mJj, saved Width 75 kept, both reloads drew (13-15 s) |
| Cold start 2D / 3D | same | 16.7 / 28.0 s; C 16.3 / 29.8 s |
| 2D to 3D switch | same | 16 + 28 s; one console error on final5 only, once: flowEvalTick app-channel.disposed |
| Start page, German, Export Document | works | |
| Zoom to fit | same | width unchanged after click in the test on both (389 px) |
| Own zoom kept | not settled | one final4 run did not draw after the drag; C not run |

Not done: rescue of a stuck "Computing 2 of 4" (step written in checks.mjs, not run), examples on final5, Import, Export Drawing.
