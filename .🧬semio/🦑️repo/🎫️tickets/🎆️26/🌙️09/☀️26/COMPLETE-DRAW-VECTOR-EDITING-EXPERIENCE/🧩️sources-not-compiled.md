# 🧩️ Draw product sources that no crate compiles

State: 24 December 2026, about 19:30, tree with the third build's lists applied (`unrun-draw-tests` is test-only and changes nothing here). Method: walk of `mod`, `#[path]` and `include!` from every Cargo root. Nothing was compiled. **122 non-test Rust files are compiled by no crate.**

## What "mounted by" means
A plan file (`🧵️plan-*.md`, `📦️plan-geometry-tools.md`) is not a JSON list, but `check-all-plans.py` reads it as a source: it expands its Find/Replace blocks and new files into edits and checks them against the tree. A matching find proves the anchor, not that the types still fit. "List" means a JSON list in `🧾️edits`. For `🧵️plan-regions.md` (knife, divide, trim, merge, crop, shape builder, blob brush; decided for the first update, after `select-same`) the plan is complete, with its command laws in list `regions-command-laws`.

## Features a person would miss

No row below has a command, a tool, an inspector field or an icon in the running program. In the live terminology only `corner_radius` (option of the rounded-rectangle tool) and `guides` exist; every other word has to come with its mount.

| Feature (what a person gets) | Sources | Mounted by | Missing besides mounting; EN / DE words |
|---|---|---|---|
| Variable stroke width (width tool, stops in the inspector) | geometry, tool, grab, overlay, command, panel | `🧵️plan-outlines.md`, geometry also `📦️plan-geometry-tools.md` | persisted `StrokeStyle.widthProfile` (`🧵️plan-width-profile.md`, no list), codecs, rendering, export. Words in the plan: Width / Breite, Edit Width Profile / Breitenprofil bearbeiten |
| Live corners (radius on any corner) | geometry, command `set-path-corners` | `🧵️plan-outlines.md` | persisted `DrawingPathBody.corners` (`🧵️plan-corners.md`, no list), rendering, inspector field, canvas handle. Set Corner Radius / Eckenradius setzen |
| Knife | geometry | `📦️plan-geometry-tools.md`; tool, gesture, command, words: `🧵️plan-regions.md` | applying the plan |
| Curvature tool | geometry, draft, canvas session | `📦️plan-geometry-tools.md`, `🧵️plan-tools.md` | tool registration, icon. Curvature / Kurvenzug |
| Shape builder | face picking | `📦️plan-geometry-tools.md` | tool, preview, command; words not checked |
| Blob brush | blob merge | `📦️plan-geometry-tools.md` | tool; words not checked |
| One-sided offset of open paths | geometry, region step | `📦️plan-geometry-tools.md`, `🧵️plan-outlines.md` | inspector field. One Side / Eine Seite |
| Divide, trim, merge, crop | geometry | `📦️plan-geometry-tools.md`; commands, buttons, words: `🧵️plan-regions.md` | applying the plan |
| Align and average anchors | geometry | `🧵️plan-tools.md` | commands. Average Anchors / Ankerpunkte mitteln (and the four align labels) |
| Scale strokes and effects | geometry | `🧵️plan-tools.md` | option in the transform UI; words not checked |
| Gradient drag on the canvas | geometry | `🧵️plan-tools.md` | tool. Gradient / Verlauf |
| Measure distances with Alt, pair distances | geometry, labels, overlay | `🧵️plan-tools.md`; pair distances panel: list `guides` | gesture, modifier help; words not checked |
| Select same | geometry | `🧵️plan-regions.md` | commands; words not checked |
| Two-finger transform of the selection | `canvas-pinch` | `🧵️plan-tools.md` | command, gesture help. Transform with Two Fingers / Mit zwei Fingern transformieren |
| Refusing an edit too large for a shared drawing; placing region results | `admit-edit`, `edit-limits`, `place` | `🧵️plan-tools.md`, `🧵️plan-regions.md` | a safety rule, not a feature. **Without it such an edit is not refused up front; what happens instead was not checked** |
| Guides | schema, 4 events, command, panel | list `guides` | the list (after the release) |
| Presentation, outline view, pixel grid | command, geometry | lists `view-features`, `view-mounts` | the lists |
| Colour vision preview, pattern, stroke paint, pattern transform, thumbnail | command, option, panel, schema | list `colour-interface` | the list |
| Swatch groups | schema | list `colour-modules` | **swatch events (`📚️swatch-groups/🧾️events`) and `swatch-extraction`: no list or plan mounts them** |
| PDF import and "open PDF" | deserializer, admission | lists `pdf-import-port`, `paged-imports` | the lists. Old `open-pdf`, `import-pdf/🦀️.rs` are replaced |
| WebP, GIF, JPEG, multi-scale export | serializers, panel, plan geometry | list `export-route` | the list |
| EPS export | serializer, writer | list `eps-export` | the list and split crates |
| Own fonts, replace a font | schema, 5 mutations | lists `fonts-phase-b`, `guides` | the lists |
| Picture original | schema | list `picture-original` | stage 2 |
| Rebase of a running import over others' edits | `🔀️rebase`, `🔀️rebase/🖼️images` | list `publication-path` (its `🦀️.rs` mounts `images`) | the list |

## Assigned for the first update (coordinator, 24 December)
| Feature | Owner |
|---|---|
| Round corners, as a command | a77aec7ec1d575e8a |
| Select same; align and average anchors | ab7333e017bc355d1 |
| Knife; divide, trim, merge, crop | a063d221413bc7332 |

## Left over, no user value on their own
- Old picture publication (`🚪️io/🖼️image/🧬️blob`, 12 files), `original-jpeg`, `original-png`, `reserved-image`, `original-picker`: list `dead-code` deletes them.
- `point-preview`: list `unrun-draw-tests` deletes it.
- The rest, which no list or plan mounts, is judged below.

## Leftovers: dead or waiting
Judged from heads, references and ticket notes; nothing was compiled. Paths under `…/✳️any/🧬️schema` unless said otherwise.

### Removal list for the first update (dead)
| Path | Why |
|---|---|
| `🎬️scene/🖼️asset` | only user is the unmounted raster cluster |
| `🎬️scene/🧵️mounted/🏗️raster-rebuild`, `📥️raster-session.rs`, `🔖️raster-reference`, `🖼️asset`, `🖼️visible-raster-roots.rs`, `🗃️raster-cache` | unmounted since 20 December (`🧯️compile-repair-dec22.md`: "decision"); built around stored raster references, which return only as a rewritten stage 2 of pictures |
| `📸️snapshot/🌱️minimal` | `MinimalDrawingBirth` has no caller; lists `guides` and `fonts-phase-b` edit it and must drop those edits |
| `…/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/🖼️canvas/📤️json` | `ViewerImageJson` has no caller |
| `…/✳️any/✏️editor/🎮️commands/📂️open-pdf` (not under `🧬️schema`) | replaced by the PDF import lists (`pdf-import-port`, `paged-imports`); no command mounts it |
| `DrawingSession::preview_fields`/`field_preview`, `DrawingGesturePreview::effect`, the canvas painter's `effected` branch | nothing fills them after list `inspector-live-effects`; check `view::preview_scopes` for other users first |
| utility id `selectMarquee` (tool context, canvas tool guard, gesture owner, snapping) | declared nowhere; Select does the same since list `frame-select-with-select` |

Remove each with its tests and TypeScript twin. Before applying: search the pending lists again for the path. (`🧬️blob`, the originals and `point-preview` are already deleted by `dead-code` and `unrun-draw-tests`.)

### Waiting (keep)
| Path | Waits for |
|---|---|
| inspector sections `📌️panels/🔍️properties/{📤️export,📏️guides,🪄️width-profile,🧱️pattern,📏️pair-distances}` | the first update: `🔍️properties` mounts only the actions and transform sections, so none of their fields is shown |
| `🎮️commands/{📥️import-svg,📥️import-pdf}` | leftovers: `importDocument` takes `.svg` and `.pdf` |
| `📏️measure-tool`, canvas `📏️measure`, utility `measure` | the first update: not mounted, not declared in the manifest, the window transient has no `measured` field and no release calls it |
| `🧾️row-ledger` | registration by hand (`🏔️large-drawings.md`): without it **undo history has no memory limit by row bytes** (`HISTORY_ROW_BYTES` is read nowhere else) |
| `🎨️fill/📚️swatch-groups/🧾️events`, `🧮️geometry/🎨️swatch-extraction` | the swatch schema (`🎨️plan-swatch-schema.md`), no list |

## Claims checked against the command list
Command list of cut `27dbb94da19c` (`~/.l/3f08/c/27dbb94da19c`) and of build 3: the same 44 commands and 21 tools; build 3 adds only the options `textWeight`, `toggleBold`, `toggleItalic`. Checked in the sources, not by using the program.
- `🧭️third-build.md` "Present": tools, exports (SVG, PNG, PDF, DXF, DWG, TXT, JSON; scale, selection, clipboard), paste in place, masks, boolean, offset, trace are there. **Corrected**: gradients are fill only and pattern fill cannot be chosen; real-time collaboration needs a hub and the static site has none; rulers are in, only guides are not.
- `📋️feature-matrix-dec22.md` "State … first version in source": text to outlines is there as "Create Outlines" (`outlineStroke`; an earlier line here saying it is not offered was wrong, only `toPath` refuses text); gradient strokes and choosing a pattern fill are not offered; manual guides are not in the program. It is a dated snapshot and was not edited.
- `👀️newcomer-review.md`: its findings are about the shell's behaviour; the commands it names exist. Nothing contradicted; nothing re-walked.
- Not checked: behaviour claims (pen curves by dragging, space pan, SVG `use`/`symbol` import, layer drag, units and reference point).

## An oversized edit in a shared drawing, without `admit-edit`
Read from code; nothing was run. It matters only with a hub.
- Mounting `admit-edit` alone would change nothing: `shared_drawing()` answers `false`.
- Over 64 MiB, or over 65,536 rows: refused before it is recorded, with a notice (`sync.edit-too-large`, `mutation.too-large`). Not silent, nothing lost.
- Draw declares no mutation `sync_bounded`, so no size per operation is checked at admission.
- Below that the author keeps the edit and it is sent. **An edit without a transaction is cut into several batches** (256 KiB, 8,192 operations; `document_backbone_batches` keeps only a transaction together), although the constant's comment says a sender never splits an edit. So others can receive it in parts, and the hub can accept one part and refuse another.
- If the outbound queue (128 MiB) is full, the send fails and the batches not yet sent have already been taken out of the outbox: the author keeps the change, the others never get it. An error is returned; **whether the person sees it was not traced**.
- Answer: no silent loss found for the person who made the edit; possible partial delivery to the others. Not traced: the mounted paged publication path's own send, and what the client does with a hub refusal. A two-client test with a 10,000-operation edit would settle it.

## TypeScript twins
The running program is the Rust component; draw's TypeScript modules are second implementations for tests. So "not in the program" holds for all of them and says nothing. **81 non-test TypeScript files are imported by no test and no script either** (mostly codec and mutation mirrors, viewer and config schemas; also `anchor-alignment`, `appearance-scale`, `curvature(+draft)`, `gradient-drag`, `measure`, `measure-labels`, `swatch-extraction`, `export-scales`, `export-runs`, swatch groups and events, `open-pdf`, `import-pdf`). The import walk follows relative imports only, so a file reached through a package alias would be listed wrongly. Where a twin is tested (width profile, corner rounding, knife), a green test shows the TypeScript side only: the Rust beside it was never compiled.

## Claims
- The page (title, description, manifest of the static site) claims only "Vector drawing in the browser. / Vektorzeichnen im Browser." True. The command manifest and the gesture help name none of the features above.
- `🧭️third-build.md` section 4 "In a wave (after the release)" lists width profile, knife, blob brush, shape builder and curvature as if a wave held them: they have sources and hand plans, **no edit list**. Corrected there. Layer-list eye and lock buttons were still listed as later; they are in build 3.
- `✅️acceptance.md` (generated, not edited) has rows and "Suspected product faults" for guides ("add by command, from the inspector, snap to a guide"). Guides are **not in the program**: these are not faults, the rows cannot pass until list `guides`.
- **Not checked**: the other "Present" entries of section 4 (compiled modules, not walked), `👀️newcomer-review.md`, `📋️feature-matrix-dec22.md`.
