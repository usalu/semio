# Handcrafted UI, stream G (EN 1995, EN 1996, EN 1999), 2026-12-07

## Status
- Compile and test status: UNVERIFIED. Only the panels crate compiled (via capacity wrapper). The final plain `repo cargo ... check` of app-surface and the three scene crates was REFUSED: exit 2, "Repository Cargo cannot start natively: no machine capacity grant or registered Cargo tool is available". Editor/viewer crates and all new tests have never been compiled or run.
- Re-run `repo cargo --store=shared --configuration=prototype -- check|test -p <crate>` per crate once a grant is available. Expect small compile fixes (API-shape assumptions: command JSON walker, DataColumn.values, FieldKind re-export, Diagram2d path, signature_worst_check prefixes, full_showcase content assumptions).

## Modes and windows
- EN 1995: Members, Connections, Fire (signature: notch elevation, fastener plan, charred section, kmod matrix).
- EN 1996: Walls, Concentrated loads, Lateral loads (signature: wall elevation with held edges, eccentricity, reduction, lateral).
- EN 1999: Members (alloy picker), HAZ and welds (true cross-section profile with b_haz zones per 6.1.6), Stability (buckling).
- Per-mode layouts for desktop, tablet, mobile; viewers drop outliner/properties. Each app calls `register_workspace` and folds mode_def, window_kind_def, named_layout; `app_disagreement` test per app.
- Edit path only via existing commands (setField, setFields, insertItem, removeItem, applyRemedy); tests assert command payloads.

## Notes
- Shell-hook mode limitation: resolved by the mode-aware seam (`workspace_layout_choice(variant, viewer, mode, device)`).
- `modes::edit` retained as a windows mount only (layout/definition removed).
- Viewer path-mounts the editor's self-contained field-meta (purity policy forbids textual `::editor::` import).
- HAZ drawing assumptions: the model has no per-plate coordinates; plates are derived from section kind (I: 4 flanges + web, channel, RHS/box 4 walls, angle 2 legs); plate-to-element mapping is one-to-one when counts match, otherwise all plates of the class. Free outlines and tubes get no zones.
- Fixtures: `✏️editor/🧪️tests/🖐️handcrafted/🔣️.json` per norm; READMEs updated (en, de); TS mode ids updated.
- Shared building blocks: new additive `handcrafted-workspace` (kit A, seam-owned) and `handcrafted-signature` in panels (kit B).
