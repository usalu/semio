# Exploratory test of the first browser build (round 1)

Build: `.cache/scratch/gltf-explore` (not modified). Playwright Chromium, 1440x900, en-US unless noted, on macOS.
Screenshots are in `🗑️generated/explore/`. Driver and helpers: `explore-driver.ts`, `explore-run.sh`, `explore-*.js`, `explore-validate.ts`, `explore-large.py`.

"Fresh" means a new browser context (empty storage) after the start overlay has gone.

## Bugs, ranked

Severity: S1 data loss or core workflow dead, S2 feature broken, S3 wrong or confusing, S4 cosmetic.

| # | Sev | Steps | Expected | Actual and error text | Screenshot | Likely place |
|---|-----|-------|----------|-----------------------|------------|--------------|
| 1 | S1 | Fresh. Inspector "Add box". Wait 5 s. Reload. (Reproduced twice.) | Box is there | "“Untitled” stopped loading. Nothing is written to it meanwhile." `plugin.document-load.history-invalid ... rejected at DecodeForward: Replay: checksum mismatch in header at offset 20`. "Open the previous copy" opens an empty document: the work is lost. An unedited example does survive a reload. | 32-after-reload, 36-reload-box-43s, 33-previous, 34-previous-open | Written history archive (store replay). Unproven link to bug 4 |
| 2 | S1 | Fresh. Add box. Type a value in Position X or Scale Y, press Enter or Tab. Same for material Base colour and light Intensity. | Value applied | `toolTransaction.shape: verb "gltfSetTransform" streamed or aborted no tool transaction` (also `gltfSetMaterial`, `gltfSetProperty`). Toast "This step could not be carried out, so it was stopped." After the Transform or Material refusal the program is dead: every later command (undo, redo, duplicate, hover, select) is `turn.operation-refused: derived operation requires its installed semantic factory`. The field keeps showing the typed value. Rename and gizmo drags work. | 28-posx, 30-redo | `plugin/🧵️instance/.../🧵️instance-root/🦀️.rs:145` (check); the Inspector rows send a streamed phase for `gltfSet*` (`✏️editor/📌️panels/🔍️inspection/🦀️.rs:54,190,230-251`) without opening a transaction |
| 3 | S1 | Fresh. Drop a corrupt file (`invalid-json-syntax.glb`, `truncated-bin-chunk.glb`, or any non-zip named `.zip`). | An error naming the problem; next file opens | "Importing “…”…" for ever (more than 60 s), no error. Later valid files are ignored. After "Cancel" the toast goes, but drop does nothing and "Open files" opens no chooser until the page is reloaded. No console message. | 95-still-importing (96-valid-after-corrupt), 97-after-cancel, 100-drop-after-cancel, 167-zip-later | gltf import job: the failure never completes or releases the import slot |
| 4 | S1 | Any edit (Add box). | No errors | `PAGEERROR TypeError: w.unwritten?.status is not a function` on every storage status event. | (console) | `🏛️ShellHost/🧵️backbone-worker/📬️document-event-messages/🟦️.ts:210` calls `status()`; `GuestUnwrittenEditsV1` (`🚑️guest-recovery/🟦️.ts:151`) has no such method in current source either |
| 5 | S1 | Open `textured-10mb.glb` (11.7 MB) with "Open files"; or `scene.gltf` + `scene.bin` + images (6 MB) together. | Opens | "“textured-10mb.glb” could not be opened as a document." then "“Editor” could not be loaded". `GltfSnapshot document of 10108021 bytes cannot be reopened: limit exceeded: wire value materialization exceeds max_total_alloc` (the second case: 3326342 bytes). `DocumentArchiveStalledError: ... no progress at 410 of 411`. Guest memory at 80 percent of 2 GiB. The overlay "The document is still loading" stays under the error toast. | 77-tex-done, 168-multi | Document reopen limits (`PackLimits.max_total_alloc`, `plugin/⚛️reactor/🔄️turn/📥️receiving/`) and snapshot wire size |
| 6 | S1 | Choose example Demo, Articulated figure or Furnished room; in other sessions Material balls after a few seconds of work, and the German run. | Example opens once | About 31 s later the whole app restarts by itself ("Opening the drawing again…", boot screen "16 % · 11.2 of 67.8 MB"). `[os-shell] start.reloaded: no answer`. A second time: `start.stuck: no answer, again after a reload`, and the user is thrown into "Documents in this browser" with "“Material balls” stopped loading", while working. | 12-demo-again, 52-move-gizmo then 54-after-drag | `📚️DocumentLibrary/🧭️session/🟦️.ts` (`START_WATCH_V1`, `watchStartV1`), `🪝️shell/🟦️.tsx:213`; possibly provoked by the refused Outliner report |
| 7 | S1 | Load any edited document; press "Viewer". | Viewer opens | Nothing changes (button looks pressed). `role switch to viewer failed ... history-invalid ... checksum mismatch in header at offset 20`. | 162-viewer | Same root as bug 1 |
| 8 | S2 | Open the page (empty document). Also with the stock Playwright settings (`look.ts`). | Usable in about 2 s | Modal "Opening…", then "The document is still loading", then "takes unusually long to open" for 30.7 to 32 s every time. Its lower buttons are clipped ("Download the stored file"). | 01-start, 02-after20s, plain/20 | Opening gate waits for the refused Outliner until a timeout (inference) |
| 9 | S2 | Example "Demo". Then "Save as .glb". | A visible model that can be saved | Nothing visible (only grid lines, looks broken). Save refused: `gltf.command.the-document-has-missing-external-resources: texture.png belongs to this document but is not loaded`. | 05-demo, 157-demo | `📚️examples/🎬️demo/🖼️assets/🗣️.dsl.semio:2` references `texture.png` which the example does not ship |
| 10 | S2 | Add box, open "Source", change one character in a name, "Apply". | Applied | "The draft could not be applied". `replaceSnapshotSource refused: plugin.command-wire-exceeds-maximum: ... 10761 bytes over 8192`. Source editing works for almost no real document. | 152-source-applied | 8192-byte command wire limit for `replaceSnapshotSource` |
| 11 | S2 | Add several shapes (12 nodes), open "Source". Also 2000-node file. | Source text | "This view could not be drawn" + raw Rust debug dump `Credits { usage: SurfaceReconcileUsage { nodes: 47, items: 4098, ... max_items: 4097 ...`; large file: `ui.fixed-capacity: fixed UI admission failed at ui-document.nodes (128)`. | 27-Source | Source window is not paged; surface reconcile limits |
| 12 | S2 | Figure or Morph example, or "Animate translation". | A visible transport bar | The bar is squashed to 13 px at the bottom edge, under the Transform toolbar; clip selector, time and speed are covered or unreadable. Keyboard and accessible names work. | 08-figure, 09-morph, 137-animated | `🌐️World3dHost/🎞️rig/🎛️transport-bar/🟦️.tsx:51` and the viewport toolbar stacking |
| 13 | S2 | Open the 7.5 MB, 500k-triangle, 2000-mesh GLB. | Opens, or says why not | Says "“large-unique.glb” could not be opened as a document." at 10.7 s, then shows it anyway at 14.6 s. Guest memory 1.79 of 2 GiB (87 percent). | 107-uniq-end | Same limits as bug 5 |
| 14 | S3 | Fresh window, Inspector "Save picture". | Button reachable | The "Preview for trying out" notice covers the bottom rows of the Inspector and intercepts the click; it also covers "Render quality". | 24-saved-glb, 40-edit-menu | Preview notice placement |
| 15 | S3 | Select a shape and edit its material, or shift-click two balls. | Material stays judgeable; selection count | Selection paints the whole object solid red or wireframe, hiding the material. With two selected the Inspector shows one name and no count. | 14-addbox, 42-shift-click | viewport selection style; inspection panel |
| 16 | S3 | Drag over empty space in the viewport, with and without Shift. | Box selection | Orbits (plain drag) or does nothing visible (Shift); no box selection found. "Actions > Set Selection Mode…" not explored. | 43-box-drag, 46-after-shift-drag | check interaction mapping |
| 17 | S3 | "Save a file copy" prompt: edit, then pick an example. | Names the document | "Save a file copy of “Editor” to open it again later."; the load error also says "“Editor” could not be loaded". The header says "Saved in this browser" at the same time. | 41-state | shell document naming |
| 18 | S3 | Delete or hide everything. | Empty-state message and grid | Only crossing lines, no "Nothing to show yet". Also the look of bug 9. | 155-help, 160-hidden | `👁️viewer/🧩️surface/🪟️viewport/🦀️.rs:168` |
| 19 | S3 | Open a small file whose content is off centre (`two-nodes.gltf`). | Framed | No auto-framing (F works). | 81-two-nodes | camera on import |
| 20 | S3 | Phone 375x740. | Example picker | The "Example" picker is absent from the bar (only via menu/actions, not verified); the title is cut to "g"; side panel tabs read "A..", "C..", "H..". | 141-narrow, 149-narrow-panel | navbar layout |
| 21 | S3 | "Source" window. | Indented JSON | Indentation is not shown (textarea value has it). | 150-source | text editor whitespace rendering |
| 22 | S3 | English UI on this machine. | `0.373` | Number fields show `0,373`, `-0,95`, `1,3` while sliders and the clock show `0.80`, `1.00`. Probably the native number input following the OS locale instead of the app language (only seen on this machine). | 63-dragged-x, 23-Add-material | Inspector number inputs |
| 23 | S4 | Details window at default width. | Readable rows | "Document" and "Asset" nest their "Add" trees in the value column, labels truncated; "Source"/"Details" tabs cut off; "Render quality" toolbar clipped. | 27-Details, 122-de-room | Details layout, tab strip |
| 24 | S4 | Meta+G on two nodes; keyframe list. | Named group; X/Y/Z | Group node has an empty name; keyframe rows read "Value 0/1/2". Slider thumbs cover the first digit of "1.00". | 159-group, 138-keyframes, 23-Add-material | group command, inspection panel |

Recurring console noise in every run (part of the known Outliner refusal): `guest UI patch refused ... unnamedControl, node 21`, `refreshUi dropped requested body "gltf-outliner"`, `PluginUiIntakeRejectedError`.
No failed network requests and no HTTP errors were seen.

## Measured times

| What | Time |
|------|------|
| Page ready (`data-semio-os-ready`) | 1.7 to 2.2 s |
| Empty document usable | 30.7 to 32 s |
| Example, first canvas | Balls 1.2 s (settled 2.6), Morph 1.5 (3.6), Lights 2.4 (2.5), Demo 1.6, Figure 1.2, Room 2.1; Demo/Figure/Room then restart at about 31 s, final at 35 to 40 s |
| Add shape/light/camera/material to Inspector | 0.5 to 0.7 s |
| Click select | 0.48 s (balls), 0.73 s (2000 nodes) |
| Open `triangle.zip` / `two-nodes.gltf` / exported `.gltf` | 3.7 / 1.4 / 3.7 s |
| Open 500k triangles, 2000 instances of one mesh (128 KB) | 2.3 s |
| Open 500k triangles, 2000 meshes (7.5 MB) | 14.6 s, with the false error of bug 13 |
| Orbit on 500k/2000 | median frame 16.7 ms, p95 33 ms, worst 283 ms; progressive "Drawing 1,070 of 1,999 objects" shown |
| On 500k/2000: duplicate / undo / gizmo move commit | 0.88 / 0.19 / 1.9 s |
| Save picture | 1.5 s |

## What works

- Material balls, Articulated figure, Morph weight, Lights and cameras and Furnished room render plausibly.
- Add all 6 shapes, 3 lights, 2 cameras, scene, empty node, material.
- Click select, shift-click add, click on empty space deselects; F frames.
- Gizmo move (live value, one undo step) and rotate; scale gizmo shows; keys G, R, S.
- Duplicate (button, Meta+D), Delete key, undo/redo (Meta+Z, Meta+Shift+Z), group (Meta+G), hide (H, Alt+H), rename.
- Animate translation creates a clip with keyframes; duplicate keyframe; play, pause (button and Space), time slider with arrows, clip choice (Walk, Wave), speed list.
- Save .glb, .gltf and picture; exports pass the Khronos validator with 0 errors and 0 warnings (box, 12-node scene, animated box); both formats open again.
- Open by button and drop: `.glb`, `.gltf`, `.zip` (small). Wrong type `.txt` gives "could not be opened; the current document is unchanged".
- Findings statistics; Details tree renders.
- German: menus, Inspector, example names, notices and errors are translated.
- Phone width: no sideways scroll; tabs, Add, 3D view, Source and Transform (under Utilities) are reachable.
- Keyboard: Tab order covers windows and all Inspector actions; Enter adds, Delete removes.

## Not tested or not conclusive

- Scale drag, plane handles, numeric rotation (blocked by bug 2), reparent, set default scene, remove unused, "Import into scene", add-channel fields, material assignment and textures (blocked by bug 2).
- Outliner (known refusal), so tree selection, drag reparent, search and fold.
- Missing-buffer `.gltf`, empty file, PNG, node cycle, corrupt PNG as single fresh drops: no message was seen for any of them; only missing-buffer was checked alone (20 s, silent, nothing opened). The others were dropped behind a hanging import and prove nothing.
- Draco, meshopt, quantized, WebP and 1M-triangle acceptance files.
- Offline reload, second tab, real touch devices, screen reader, contrast, focus-ring visibility (computed `outline: none` on several tab-strip buttons, not judged visually), "Keyboard Shortcuts" help (pressing `?` showed nothing).
