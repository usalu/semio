# 🔎️ Basics by reading: selection operations and inspector fields

a9ff, 27.12., 20:08–20:14, live tree, read only; nothing was run. Paths are under draw's `✳️any/✏️editor/`.

"Expected works" means: declared, routed, handled by name and ending in a document edit or a selection effect; for fields also read by the painter somewhere (checked by name, not pixel for pixel).

## Selection operations (62)

| row | verdict |
| --- | --- |
| group, duplicate, delete, ungroup, makeClippingMask, releaseClippingMask, toPath | expected works |
| bringForward, sendBackward, bringToFront, sendToBack | expected works |
| alignLeft, alignCenter, alignRight, alignTop, alignMiddle, alignBottom, distributeHorizontal, distributeVertical | expected works |
| the eight `…ToArtboard`, the six `…ToKey`, spaceHorizontal, spaceVertical | expected works |
| setX, setY, setWidth, setHeight, setRotation, setSkew | expected works |
| flipHorizontal, flipVertical, lock, unlockAll, hide, showAll, invertSelection | expected works |
| joinPaths, combinePaths, releaseCompound, cutPath, attachTextToPath, detachTextFromPath | expected works |
| toggleBold, toggleItalic (keys only, no menu or panel row) | expected works |
| duplicateAgain, leaveGroup, searchLayers, renameLayer, moveIntoGroup, moveOutOfGroup | expected works |

The session of `editSelection` is new for each command, but it is filled from the interaction state (selection, points, panel settings) and the locale, so nothing these operations read is lost.

## Inspector fields (63)

| row | verdict | where |
| --- | --- | --- |
| guides.add, guides.move, guides.lock, guides.remove, guides.clear | **dead** | `📌️panels/🔍️properties/📏️guides/🦀️.rs:27,34,36,50,53` send `addGuide`, `moveGuide`, `lockGuide`, `removeGuide`, `clearGuides`; `🎮️commands/📏️guide/🦀️.rs` is mounted by no crate, and none is in `DrawingCommand` (`🦀️.rs:102`) or the manifest |
| image.replace | unsure | only the context menu (`🖱️context-menu/🦀️.rs:124`, `importImage` with `replaceId`); who opens the file picker was not read |
| all other 57: setX … setSkew, name, opacity, blendMode, fill.type/color/alpha/rule, stroke.*, layerBlur, shadow.*, isolation, maskMode, text.*, image.crop/size/reset, boolean.operation, trace.*, artboard.*, offset.*, path.simplify, node.position/type, polygon.points | expected works | |

Already known and not repeated: fields that change while dragging show no preview.

## Found beside the two lists

| what | verdict | where |
| --- | --- | --- |
| Export section: format, scales, quality, dither | **dead** | `📌️panels/🔍️properties/📤️export/🦀️.rs:28,34,40` send `editSelection` with operation `exportFormat` / `exportScales` / `exportQuality` / `exportDither`; `🎛️edit-selection/🎚️panel/🦀️.rs:29` does not handle them and the planner refuses. `choose_export_setting` (`🧬️schema/🧮️geometry/🧾️export-runs/🦀️.rs:238`) has no caller. "Export now" can only write the default, PNG at 1× |
| Width profile rows | **dead** | `📌️panels/🔍️properties/🪄️width-profile/🦀️.rs:41,44` send `editWidthProfile`; `🎮️commands/🎚️edit-width-profile` is mounted nowhere |
| Pattern "import a picture" | wrong or refused (unsure which) | `📌️panels/🔍️properties/🧱️pattern/🦀️.rs:15` sends `assetOnly`; nothing reads it (`ImportImage` has no such field) |
| Commands written and never mounted | dead | also `🎞️presentation`, `👁️set-colour-vision`, `📂️open-pdf`, `📥️import-pdf`, `📥️import-svg`, `🔘️set-path-corners`, `🤏️canvas-pinch` (the basics list's `importSvg` and `importPdf` are not declared commands). Whether another route covers any of them was not read |

## Cures (lists)

1. **export-settings** (core): `panel::handles` and `apply` take the four operations and answer `option_selection_effect(choose_export_setting(..))`; `choosing` (`🎚️panel/🦀️.rs:123`) keeps ids that start with `EXPORT_SETTING_PREFIX`, which it drops today; add the four to the operation enum of the manifest and of `🎛️edit-selection/🧬️schema/🔣️.json`.
2. **mount-guides** (core): mount `📏️guide`, add five commands to `DrawingCommand`, the manifest, the bounded tool ids and publication lanes; the bridge turns `moveGuide`'s typed text into a number.
3. **mount-width-profile** (core): the same for `editWidthProfile`.
4. **pattern-asset** (core): `ImportImage` takes `asset_only` and stores the picture without a layer, or the row goes.

## Laws

In `🧪️tests/🔬️unit/🚪️reach-laws` (now 18, parsed only): `a_guide_is_added_moved_locked_and_cleared_from_the_panel`, `the_export_section_keeps_what_is_chosen_in_it`, `every_action_a_panel_sends_is_one_the_editor_has`. All three expected red. No law for the pattern row yet.

## The general law (20:17)

In `🧪️tests/🔬️unit/🚪️reach-laws`, read from what the interface is built from: the rendered panels (one layer of every kind), the context menu's groups, the manifest's keys, tools and argument choices. Kept by hand only: two short lists with reasons (actions the framework owns; rows that rightly leave document and panel as they are). Parsed, not type-checked or run.

| law | goes red for, by reading |
| --- | --- |
| `everything_offered_is_declared_and_has_a_mounted_handler` | guides, width profile, export format/scales/quality/dither |
| `every_tool_is_declared_offered_and_known_alike` | `selectMarquee` (known, not declared), `editNodes` (declared, not in `DRAWING_UTILITY_IDS`); a half-declared Measure |
| `every_value_a_panel_writes_is_read_again` (through the app, one app per row, slow) | a row that is refused, or that changes neither document, selection nor a panel setting the inspector shows again |

Not covered: an extra argument nobody reads (`assetOnly`), a document value the painter ignores, rows only a selection of anchors or a document with guides shows, the framework's own menus. The first run will likely need entries in the second list, and repairs of the collector.

The guide, export-section, panel-action and measure laws are no longer in the file; they were gone before this edit, which did not remove them. These three laws replace them.

## Correction (20:18, after a063d221413bc7332, checked)

The export section, guides section, width profile and pattern rows are **not offered at all**: `📌️panels/🔍️properties/🦀️.rs` mounts only `🎬️actions` and `🎚️transform`, and draw publishes no `rulerGuides` record, so the ruler drag is not offered either. No person sees these rows. The verdict "dead" above is wrong for them: the features are missing, not broken, and "Export now writes only PNG 1×" does not apply to any shown row. I read the source files without checking that they are compiled.

For the general law this means: it reads only what is rendered, so it should **not** go red for guides, width profile or export format today. It does so once such a section is mounted without its command. The tool law's expectation is unchanged.

### aa3, Stand 20:19
- Angewendet: t83 (Mod+S, Mod+O), t84 (Plus-Taste), t85 (Ordnen mit Mod+Alt+Pfeil, mit Shift ganz nach vorn/hinten). Law `🗝️chord-bookings`: jede doppelte Belegung der Draw-Seite steht mit Grund in einer Liste; offen darin nur Mod+B.
- Nicht angewendet, nie übersetzt: t86 (`success-words`), t87 (`import-asks-before-replacing`). Snap-Schalter zeigen ihren Zustand in den Fensteroptionen: kein Wort nötig.
- Import: SVG, DXF, DWG, JSON, TXT beginnen einen frischen Verlauf: **nicht** ein Undo-Schritt. PDF-Seiten in die offene Zeichnung: ein Schritt.
- Mod+B „fett bei Text, sonst Panel“: der Host kennt die Art der Auswahl nicht; offen.
- Vom Browser nehmbare Akkorde haben alle einen anderen Weg (Ordnen: Inspektor, Kontextmenü, neue Pfeil-Akkorde; Ausblenden: Auge; Abwählen: Klick ins Leere, Mod+Alt+A; Stil kopieren: nur Befehlsliste).
