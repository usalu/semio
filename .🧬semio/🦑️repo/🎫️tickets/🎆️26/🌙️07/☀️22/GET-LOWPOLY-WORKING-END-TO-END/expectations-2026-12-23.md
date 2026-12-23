## 🧭 Lowpoly user expectations audit, 23 December 2026 (read-only, source)

Scope: the current source of the lowpoly subset, read by me and checked against Blockbench, Blender (low-poly work), Asset Forge and Crocotile expectations. No build, no test run, no source change.

Paths are relative to **E** = `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any`. Short forms: `manifest` = `✏️editor/📋️manifest/🦀️.rs`, `play-app` = `✏️editor/🕹️play-app/🦀️.rs`, `edit` = `✏️editor/🎭️modes/✏️edit/🦀️.rs`, `paint-uv` = `✏️editor/🎭️modes/🎨️paint/🪟️windows/🖼️uv/🦀️.rs`.

Verdicts: **Exists** (found in source, path given), **Partial**, **Missing** (searched, not found), **Hidden** (exists but not discoverable), **Confusing**, **No feedback**.

Where a note said something and the source now differs, the source wins. See section 4.

---

### Task 1. Start with an empty document

| Step | Command, control or shortcut (file:line) | Verdict |
|---|---|---|
| See an empty scene with guidance | empty hint and two first-step buttons: `✏️editor/📚️examples/🌱️empty-state/🦀️.rs:20-23`, texts `✏️editor/🗣️terminology/🦀️.rs:16-18` (en and de), shown from `play-app:9` | Exists |
| Add a cube from the empty state | `FIRST_STEPS[0]` = addPrimitive box (`empty-state:22`) | Exists |
| Create a new empty document | searched `newDocument`, `new_document`, `clearScene`, `resetScene`, `"new"` in E: not found. Only `replaceSnapshotJson` (`manifest:75`, needs raw JSON text) | Missing |
| Save the document as a file | no save command in E (only `exportMesh`, `manifest:104`); native persistence lives outside E, not checked | Missing in E |
| Know what the cube is and what to press next | Add row in catalogue (`📌️panels/🛍️catalogue/🦀️.rs:22,40-52`) has no shortcut | Hidden |

### Task 2. Model a house from a box

| Step | Command, control or shortcut (file:line) | Verdict |
|---|---|---|
| Add a cube (1 x 1 x 1) | `addPrimitive` `manifest:47`, kind select `manifest:184-190`, default size `add-primitive:63` (`PrimitiveParams::of`) | Exists. No key. |
| Resize the cube | inspector Width, Height, Depth, Segments fields, `📌️panels/🔍️inspection/🦀️.rs:117-131`, bound to `updatePrimitive` (`manifest:79`) | Partial: only for the **last-added** primitive (`add-primitive:19`, `inspection:119`) |
| Set position, rotation, scale numerically | fields per axis `inspection:108-115, 214` → `setObjectTransform` (`manifest:100`) | Exists |
| Move, rotate, scale with a gizmo | `g`, `r`, `s` (`manifest:250-252`); gizmo options `edit:145-152` | Exists |
| Scale the cube into a wall | `s` then drag, or the field above | Exists |
| Pick the top face | `4` = face granularity (`manifest:249`) | Exists |
| Extrude the top face | `e` (`manifest:231`) starts a modal extrude; live preview `play-app:65` (`play-app/👁️operation-preview`) | Exists |
| Set the extrude distance | `]` / `[` steps (`manifest:243-244`), or typed number in engagement input (`manifest:107` `engagementSubmit`) | Exists, discoverability Hidden |
| Confirm extrude | `enter` (`manifest:240`) | Exists |
| Cancel extrude | `shift+escape` (`manifest:241`). Plain Escape is **not bound** (searched all keybindings in `manifest:219-279`). The menu row (`🕹️play-app/🖱️context-menu/🦀️.rs:27`) and the operation bar (`edit/🎛️operation-engagement/🦀️.rs:82`) both **label Cancel as "escape"** | Confusing, wrong key label |
| Inset a face, bevel an edge | `i` (`manifest:232`), `b` (`manifest:233`) | Exists |
| Roof from a face | no roof command; extrude + scale with `s` | Partial (manual) |
| Undo a step | `mod+z` (`manifest:219`), redo `mod+shift+z` (`manifest:220`) | Exists |
| Feedback during the operation | status line `edit:142` (utility and selection count); live preview | Partial: status does not name the operation or its value |

### Task 3. A tree from a cylinder and cones

| Step | Command, control or shortcut (file:line) | Verdict |
|---|---|---|
| Add a cylinder | `addPrimitive kind=cylinder`, select `manifest:184-190`; catalogue row `catalogue:22` | Exists |
| Add cones | same, `kind=cone` | Exists |
| Find more primitives (torus, pyramid, wedge, stairs, tube, sphere) | only in the catalogue (`catalogue:22`, 11 kinds). The Add select (`manifest:184-190`) offers 5 | Hidden |
| Set radius, height, segments of the cone | inspector only for the last-added primitive (`inspection:117-131`) | Partial: **the first cone cannot be edited once a second primitive exists** |
| Place cones on the trunk | transform fields `inspection:108-115`, `g` (`manifest:250`) | Exists |
| Join trunk and cones into one object | `mod+j` `joinObjects` (`manifest:227`) | Exists (kernel body not read) |
| Rename an object | `patchObject` with field name (`manifest:48`); inline rename in the artifact list: not found | Partial |
| Hide the crown while placing the trunk | `h` (`manifest:229`), row icons `📌️panels/🗿️artifact/🦀️.rs:123-131` | Exists |
| Group parts (an object group) | searched E for object groups: not found; the artifact panel groups components only (`🗿️artifact/🦀️.rs:76-83`) | Missing |

### Task 4. A character with mirror

| Step | Command, control or shortcut (file:line) | Verdict |
|---|---|---|
| Mirror half of the body | `m` opens the mirror operation (`manifest:235`); command `mirror` with `axis` (`manifest:179-183`); context menu row `context-menu:40` | Exists |
| Choose the half | select faces on one side; mirror keeps the selected side when `mirrorBisect` is on (default true, `mesh-edit:234`); kernel slices and mirrors (`🎛️operations/🧲️weld/🦀️.rs:262-300`) | Exists, not run |
| Set the mirror plane | the plane is always through the **object origin** (`mesh-edit:226-235`, `MirrorParams` default). No plane placement | Missing |
| Keep mirroring after later edits (mirror modifier, symmetry toggle) | searched `mirror` and `symmetry` in E: only the one-shot command, the context menu, the axis param and labels | Missing |
| Old refusal "geometry must lie on one side" | still in the gesture kernel (`📝️journal/🏗️gestures/🧲️weld/🦀️.rs:201`), but the editor calls `operations::mirror`, which slices. Audit note on this is stale for bisect on | Changed |
| Feedback after mirror | selection is what the op returns; no count of mirrored faces shown | No feedback |
| Undo the mirror | `mod+z` (`manifest:219`) | Exists |

### Task 5. Paint a crate

| Step | Command, control or shortcut (file:line) | Verdict |
|---|---|---|
| Enter paint mode with UV window | paint mode `🎭️modes/🎨️paint/🦀️.rs` (two-window layout); mode switch control: not found in E (shell) | Partial |
| Pick brush | utility `brush`, `manifest:195`; no shortcut (searched `keybinding` for paint keys: none) | Hidden |
| Brush size, hardness, opacity | staged sliders `inspection` header, options `🛠️options/🖌️paint-params-brush`; config defaults `🎚️config/🦀️.rs:161-163` | Exists |
| Paint a stroke | `paintStroke`, `paintAt`, `canvasPointerDown/Move/Up` (`manifest:120-127`) | Exists; cost per tick grows with the stroke (audit) |
| Falloff at the rim | linear to zero at the radius (`🧬️schema/🎨️texture/🦀️.rs:126-140`) | Changed, correct |
| Eraser, eyedropper | utilities `manifest:195+`, `paintSample` (`manifest:128`) | Exists |
| Fill a region | utility `fill`, `fillTolerance` param (`🎮️commands/🖌️paint/🦀️.rs:54`) | Exists, synchronous, no cancel |
| Add a layer | `addPaintLayer` (`manifest:69`), panel `📌️panels/🗂️layers/🦀️.rs:74-79` | Exists |
| Rename, opacity, visible, duplicate, delete, move, merge, clear, blend per layer | `layers/🦀️.rs:74-100` (rows `paintLayer` ops) | Exists |
| Pick a colour from a palette or colour picker | searched E for picker, palette, swatch: not found. Colour only via eyedropper or config channels | Missing |
| Texture size | fixed 256 x 256 (audit, `🧬️schema/📸️snapshot/🦀️.rs:50`, not re-read) | Missing: no size choice |
| Keep new layers transparent | per paint and core notes, not re-verified | Not checked |

### Task 6. Fix UVs

| Step | Command, control or shortcut (file:line) | Verdict |
|---|---|---|
| Unwrap | `unwrapActive` (`manifest:62`); runs `unwrap_uv()` synchronously (`🎮️commands/🧵️uv/🦀️.rs:23`); no key | Exists, blocks the UI, no progress or cancel |
| See the UV layout | UV window, wireframe clipped to about 555 segments (audit, `paint-uv/🦀️.rs:67`) | Partial |
| Select UV islands or vertices | UV window declares no actions beyond `paintFill`, `fillBucket` (`paint-uv:18`) and no interactions (`paint-uv:32,34`) | Missing |
| Move, rotate, scale UV islands | none found | Missing |
| Checker texture to judge density | searched `checker` and `density`: not found | Missing |
| Mark a seam | `markUvSeam` (`manifest:191`), uses 3D selection (`🧵️uv/🦀️.rs:43-45`); no key | Exists, hidden |
| Clear a seam | `clearSeam` (`manifest:64`), destructive | Exists |
| Seam drawn in UV view | `paint-uv` (audit) | Not re-verified |
| Unwrap quality | kernel `surface` not read | Not checked |

### Task 7. Import a GLB, change it, export it

| Step | Command, control or shortcut (file:line) | Verdict |
|---|---|---|
| Open the import | `loadMeshRequest` (`manifest:105`); mode Add or Replace (`manifest:168-171`) | Exists |
| Drop a file | `importMeshFile` file_drop (`manifest:172`); accepted types `🚪️io/🔀️exchange/🦀️.rs:11` (glb, gltf, obj, ply, stl, zip, dwg) | Exists |
| File size limit | 8 MiB (`📤️media/🦀️.rs:21`), enforced by picker and drop | Exists |
| Import is undoable | DeleteObject and CreateObject mutations (`📤️media/🦀️.rs:54-60`) | Exists (earlier audit said it was not) |
| Progress and cancel of import | not in E; shell bounded transfer (io note) | Not found in E |
| Imported object ids | `🚪️io/🎬️scene/🦀️.rs:345-348` mints `obj-{next}`, unique only in the local snapshot | Risk: collides across users |
| Edit the imported model | select, gizmo, modal ops, paint (as tasks 2 to 5) | Exists |
| Export a model | `exportMesh` (`manifest:104`); format select `manifest:147-158`, default `glb` (`manifest:158`); GLB row says what it keeps and what it drops (`manifest:149`) | Exists |
| Export only the selection, axis, scale, triangulate, apply transforms | options `manifest:160-166`; command `📤️media/🦀️.rs:101-106` | Exists |
| Export feedback (file name, size, done) | not found in E; the file itself is handed to the host | No feedback in E |
| Round trip of a GLB (names, transforms, UVs, paint) | io note claims, `🚪️io/🎬️scene` tests not run | Not verified |

### Task 8. Work with two users

| Step | Command, control or shortcut (file:line) | Verdict |
|---|---|---|
| See the other user's camera | presence has camera and paint utility only (`👥️presence/🦀️.rs:23-28`) | Partial |
| See the other user's selection or cursor | peer selection rides on the mesh domain (audit); no peer cursor drawn (audit). Not re-verified | Not checked |
| Undo after the other user moved vertices | inverse of a move writes absolute base positions (`🧬️schema/🧬️mutations/📍️set-vertex-positions/↩️inverse/🦀️.rs:14-22`; selection motion `:26-38`) | Missing: **overwrites the other user's later move** |
| Two users add objects | `addPrimitive` and `duplicate` use `new_object_id` (`add-primitive:65`, `🗑️object`), good | Exists |
| Two users import a file | `obj-{next}` mints (`🚪️io/🎬️scene/🦀️.rs:345-348`) | Missing: collision |
| Paint conflicts | stroke stores `base_revision` (`🖌️session/🦀️.rs:220, 527`); comparison on resume not found in the lines read | Not verified |
| Conflict message or merge UI | searched E for conflict, merge-conflict: not found | Missing |

### Task 9. Use it by keyboard only

| Step | Command, control or shortcut (file:line) | Verdict |
|---|---|---|
| Undo, redo, delete, duplicate, select all, invert, hide | `manifest:219-230` | Exists |
| Granularity | `1`-`4` (`manifest:246-249`) | Exists |
| Gizmo modes and pivot | `g`, `r`, `s` (`manifest:250-252`); pivot `v` family (`manifest:273-276`) | Exists |
| Modal operations | `e`, `i`, `b`, `c`, `m`, `shift+d`, `shift+g`, `u`, `shift+m` (`manifest:231-239`), `enter`, `shift+escape` (`manifest:240-241`) | Exists; Escape issue (see Task 2) |
| Select loop or ring by key | `selectLoop` and `selectRing` declared (`manifest:89-90`), no key | Missing |
| Copy, paste | searched keybindings and E: not found; only duplicate (`mod+d`) | Missing |
| Bridge, knife, fill holes, flip normals by key | declared as commands without keys (`manifest:80-83`) | Missing |
| Type a command | engagement input `engagementInput` (`manifest:112`) with placeholder "Enter a mesh command" (`terminology`) | Exists, syntax undocumented |
| Focus visible, focus order, keyboard help, shortcut list | searched E for focus, tabindex, aria, help: not found (`aria` matched only "invariant") | Missing |
| Select an object without a mouse | object list and tree rows are in panels; keyboard navigation of the tree is shell-owned, not in E | Not found in E |

### Task 10. Use it in German

| Step | Command, control or shortcut (file:line) | Verdict |
|---|---|---|
| Labels in German | every `LocalizedLabel::native` has `native_de`; terminology `🗣️terminology/🦀️.rs` is complete for the lines read | Exists |
| Operation names and hints | `manifest` labels and `action_describe` in German (e.g. `manifest:364`) | Exists |
| Fault notices in German | `🧬️schema/⚠️faults/🦀️.rs:9` macro takes `$en` and `$de` per row | Exists |
| Export format descriptions | `manifest:149-152` German column | Exists |
| Correct German terms | `terminology:30` "Ico Sphere" = "Ikokugel" (wrong term, should read Ikosphäre); `terminology` "Kind" = "Art" | Confusing |
| Shortcut labels | menu shows raw keys such as `shift+d` (`context-menu:35-46`), no localized key names | Confusing |
| Literal English text outside labels | searched `format!` UI text: only the log text at `🖌️session/🦀️.rs:137` (log only). Not exhaustive | Not found |
| Cause and remedy for every fault in German | depends on each row; not checked row by row | Not checked |

### Task 11. Use it on a phone

| Step | Command, control or shortcut (file:line) | Verdict |
|---|---|---|
| Layout for narrow screens | `edit:57-63` fixed horizontal split with one Model window at 100 %. No breakpoint | Missing |
| Phone-sized controls | searched E for mobile, touch, narrow, breakpoint, compact, responsive, phone, tablet: no lowpoly hits (only data uses of "compact") | Missing |
| Touch gestures on the model | framework World3d host touch (viewport audit, not re-verified in the framework); lowpoly configures nothing touch-specific | Not checked |
| Confirm or cancel a modal op without keys | context menu rows `context-menu:25-28` (confirm, cancel) when the menu is reachable | Partial |
| Reach the commands | quick rail `edit:145-163`, possible engagements `edit:177-179` (triangulate only) | Partial |
| Open the command line on phone | engagement input `manifest:112` | Exists |

---

## Missing points, ranked by how much they hurt

Owner areas are from the plan's area table.

1. **Undo after another user's edit overwrites their work.** Inverses restore absolute positions (`set-vertex-positions/↩️inverse/🦀️.rs:14-22`). Owner: **multiuser**.
2. **Escape does not cancel a modal operation.** Only `shift+escape` is bound (`manifest:241`), while the menu and bar say "escape" (`context-menu:27`, `operation-engagement:82`). Owner: **viewport**.
3. **UV editing does not exist.** No island select, move, rotate, scale, or checker (`paint-uv:18,32,34`). Owner: **uv**.
4. **Unwrap and fill freeze the UI with no progress or cancel.** `unwrap_uv()` runs to completion (`uv/🦀️.rs:23`); fill is a single call (`paint/🦀️.rs:54`). Owner: **jobs**.
5. **No keyboard help, focus order or ARIA.** Shortcuts are invisible; no `aria-keyshortcuts` in lowpoly. Owner: **viewport**.
6. **Imported objects collide across users.** `obj-{next}` (`🚪️io/🎬️scene/🦀️.rs:345-348`). Owner: **io**.
7. **Only the last-added primitive can be edited.** Radius, height, and segments of earlier primitives are locked (`inspection:119`). Owner: **modeling**.
8. **No phone or touch layout.** One fixed horizontal split (`edit:57-63`), no breakpoints, no touch configuration. Owner: **viewport**.
9. **No numeric entry in the gizmo drag and no snap in it.** Typed values only through the command line (`manifest:107`). Owner: **viewport**.
10. **No copy, paste, or object groups.** Searched keybindings and E: none. Owner: **objects**.

Also noted, below the top ten: mirror plane fixed at the object origin and no mirror modifier (**modeling**); no colour picker or palette (**paint**); texture fixed at 256 (**paint**); viewer re-encodes the paint PNG on every render (`👁️viewer/🎭️modes/👁️view/🪟️windows/🌐️model/🦀️.rs:79`, **io**); German term "Ikokugel" (`terminology:30`, **viewport**); shortcuts for paint tools, select loop, bridge, knife (**viewport**, **paint**).

## 4. Notes that the source no longer supports

| Earlier note said | Source now |
|---|---|
| Viewer draws every object as a placeholder box (audit-io) | Viewer builds real meshes with paint and three display tabs (`👁️viewer/.../🌐️model/🦀️.rs:60-85`) |
| No live preview for modal operations (audit-viewport) | Preview exists (`play-app:65`, `play-app/👁️operation-preview`) |
| No context menu (audit-viewport) | Context menu exists (`play-app/🖱️context-menu/🦀️.rs`) |
| Import replaces the whole document, not undoable (audit-io) | Add or Replace, undoable (`📤️media/🦀️.rs:54-60`) |
| Delete rebuilds from faces and drops seams (audit-modeling) | Delete uses `operations::delete` (`🗑️object/🦀️.rs:438`); `from_faces` not found in E |
| Brush falloff stays at hardness at the rim (audit-paint) | Linear to zero (`🧬️schema/🎨️texture/🦀️.rs:126-140`) |
| Layer panel is read-only, no UI for ops (audit-paint) | Full layer rows (`📌️panels/🗂️layers/🦀️.rs:74-100`) |
| No gumball pivot choice (audit-viewport) | Pivot keys `v` family (`manifest:273-276`) |
| No 4,096 run cap and 8 layer cap remain (paint note) | Not re-verified |
| Examples dropped from the manifest (audit-io) | `play-app:125-128` lists examples |
| Object-level selection and inspector had no transform fields (audit-modeling) | Position, rotation, scale and dimensions fields (`inspection:108-115, 214`) |

## 5. Not found (where I searched)

- New or clear document command: E, all `.rs` (`newDocument`, `new_document`, `clearScene`, `resetScene`).
- Colour picker or palette: E, all `.rs` (`picker`, `palette`, `swatch`).
- Copy and paste: E keybindings and `.rs` (`copy`, `paste`).
- Object groups: E `.rs` (`group`; only component groups in `📌️panels/🗿️artifact`).
- Focus, tab order, ARIA, keyboard help: E `.rs` (`focus`, `tabindex`, `aria`).
- Phone or touch layout: E `.rs` (`mobile`, `touch`, `narrow`, `breakpoint`, `responsive`, `phone`, `tablet`).
- Gumball numeric entry: `🎮️commands/🧲️transform/🦀️.rs`, `edit` (`numeric`, `typed`).
- Import progress and cancel: E `.rs` (io, media).
- Export feedback: E `.rs` (media).
- UV checker, density, island transform: E `.rs` (`checker`, `density`).
- Plain Escape binding: E `manifest.rs` keybindings.

## 6. Not done and not verified

- No build, no test run. Claims about runtime behaviour (preview, drag feel, round trips, the mirror on a real character) are source reading only.
- Items marked "audit" or "note" are repeated from the notes and were not re-read.
- Framework code (World3d touch, shell file transfer, focus handling in the shell) is outside E and was not read.
- A tool hook asked me to file a blocker report after failed Bash calls. I did not, because this read-only audit has no blocker to report.

**Correction (multiuser area):** point 1 is wrong. Undo appends a Revert event and replays the edits of others, so it does not overwrite later work. See `multiuser-2026-12-23.md`.
