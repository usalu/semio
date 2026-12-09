# Handcrafted norm UI audit (2026-12-08)

Read-only audit against `handcrafted-norm-uis-2026-12-07.md` and `mode-layout-seam-2026-12-07.md`. Method: grep, find and reading only; no builds, no cargo, no source edits.

Base path for every row: `✏️s/🔌️plugins/📕️norm/🗿️artifacts/<norm>/🏅️standards/🔖️1/🪆️subsets/✳️any/`

Shared workspace module: `✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface/🖐️handcrafted-workspace/🦀️.rs` (exists, exports `Workspace`, `register_workspace`, `workspace_layout_choice`, `app_disagreement`).

## Cross-cutting findings

- No norm artifact calls `edit_mode_definition`, `visual_layout_with`, `view_layout_with` or `visual_layout_roles` any more (0 hits across all 15). The shell call-site part of the spec is done.
- Every norm's editor and viewer entry file builds its workspace from `handcrafted::workspace(...)` or from `modes/🧰️workspace` and registers it. Registration is present for all 15 norms.
- Generic windows still ship as per-norm copies. `✏️editor/🪟️windows/✅️checks`, `🌲️outliner` and `🧾️properties` (and the viewer checks window) are the same file in every norm with only the norm name and entity kinds swapped. Example: the EN 1990 and EN 1991 checks windows differ only in `en1990`/`en1991` identifiers. The spec asks for shared building blocks, not copies.
- The handcrafted modes still reference the generic windows `checks`, `outliner`, `properties`, `diagrams` and `viewport` in every norm. Only the signature windows are norm-specific.
- en/de: no single-language `LocalizedLabel::native("…")` or single-argument `say("…")` literal found in any handcrafted or modes file. Every mode carries `en` and `de`. This is a pattern search, not a full read of every string.

## Per-norm gaps

| Norm | Handcrafted folder | Registered via `register_workspace` (editor / viewer) | Editor and viewer use it | en/de | Handcrafted test (editor / viewer) | Generic or copy-pasted gaps |
|---|---|---|---|---|---|---|
| EN 1990 | yes, `🖐️handcrafted/` with combinations, reliability, fatigue modes and signature windows | yes / yes (top-level) | yes / yes | yes | yes (+ `🔣️.json`) / yes (+ `🔣️.json`) | `mobile`, `tabs`, `joined`, `one`, `viewer_drops` are byte-identical to EN 1991. Checks, outliner and properties windows are per-norm copies. |
| DIN V 18599 | yes, zones, balance, systems modes; windows energy-flow, system-chain, monthly-balance, zone-tree | yes via `handcrafted::register` / yes | yes / yes | yes | yes / **missing** (no viewer test, no viewer `🔣️.json`) | Checks and outliner copies. Viewer has no handcrafted test. |
| EN 1991 | yes, imposed, snow, wind, thermal-accidental modes; windows snow-roof, wind-zones, imposed-categories, thermal-accidental | yes (top-level) / yes | yes / yes | yes | yes / yes | Helpers copied verbatim from EN 1990. Checks, outliner and properties copies. |
| EN 1992 | **no** `🖐️handcrafted/`. Workspace lives in `✏️editor/🎭️modes/🧰️workspace/` and `👁️viewer/🎭️modes/🧰️workspace/` with modes sections, members, serviceability and signature, crack, strain windows | yes (top-level) / yes | yes / yes | yes (mode and window labels) | yes / yes | Folder location gap. `window_id`, `window_kinds` and `register` are byte-identical with EN 1993 and EN 1994. `mode()` in EN 1993 and EN 1994 is identical. Generic checks, outliner and properties in `modes/✏️edit`. |
| EN 1993 | **no** `🖐️handcrafted/`. Workspace in `modes/🧰️workspace/` with members, connections, stability modes; signature, buckling, connection, profile windows | yes (top-level) / yes | yes / yes | yes | yes / yes | Folder location gap. Copy-paste with EN 1992 and EN 1994 (see EN 1992). Generic checks, outliner and properties. |
| EN 1994 | **no** `🖐️handcrafted/`. Workspace in `modes/🧰️workspace/` with beams, shear-connection, slabs modes; composite, studs, slab windows | yes (top-level) / yes | yes / yes | yes | yes / yes | Folder location gap. Copy-paste with EN 1992 and EN 1993 (see EN 1992). Generic checks, outliner and properties. |
| EN 1995 | yes at `🖐️handcrafted/🦀️.rs` (no `🪟️windows/` subfolder). Modes connections, fire, members. Signature windows only as functions (kmod, notch, fasteners, charring) | yes (top-level) / yes | yes / yes | yes | yes / **missing** | Handcrafted test and `🦀️.rs` for the scene sit under `🎬️scene/🖐️handcrafted/` (misplaced). `body_key` and `paths` are byte-identical with EN 1996 and EN 1999. Generic checks, outliner and properties. |
| EN 1996 | yes at `🖐️handcrafted/🦀️.rs`. Modes walls, concentrated, lateral. Signature windows as functions (elevation, reduction, eccentricity, lateral) | yes (top-level) / yes | yes / yes | yes | yes / **missing** (viewer has only `🧪️tests/🔬️unit/`) | Scene-located handcrafted files under `🎬️scene/🖐️handcrafted/` (misplaced). `body_key`, `paths` identical with EN 1995 and EN 1999. `mode` identical with EN 1999. Generic checks, outliner and properties. |
| EN 1997 | yes. Modes foundations, ground, retaining. Windows soil-profile, footing, retaining-wall, design-approach | yes via `handcrafted::register` / yes | yes / yes | yes | yes / **missing** | `mode`, `body_key`, `group_row`, `add_row`, `token`, `window_id` are copies of EN 1998. `mode` is identical to EN 1995 and EN 1998. Generic checks, outliner and properties. |
| EN 1998 | yes. Modes site, building, elements. Windows design-spectrum, storey-stack, elements | yes via `handcrafted::register` / yes | yes / yes | yes | yes / **missing** | Copy of EN 1997 helpers (see EN 1997). Generic checks, outliner and properties. |
| EN 1999 | yes at `🖐️handcrafted/🦀️.rs`. Modes members, haz, stability. Signature windows as functions (alloy, haz, buckling) | yes (top-level) / yes | yes / yes | yes | yes / **missing** | Scene-located handcrafted files under `🎬️scene/🖐️handcrafted/` (misplaced). `body_key`, `paths` identical with EN 1995 and EN 1996. `mode` identical with EN 1996. Generic checks, outliner and properties. |
| DIN 4108 | yes. Modes buildup, moisture, summer, bridges. Windows layer-stack, moisture, thermal-bridges, solar-input, packages | yes via `handcrafted::register` / yes | yes / yes | yes | yes / **missing** | `tabs`, `stacked`, `mode`, `group_row`, `add_row`, `body_key`, `window_id` are byte-identical with DIN EN 16798. Generic checks, outliner and properties. |
| DIN EN 16798 | yes. Modes rooms, comfort, ventilation. Windows room-table, comfort-chart, ventilation | yes via `handcrafted::register` / yes | yes / yes | yes | yes / **missing** | Copy of DIN 4108 helpers (see DIN 4108). Generic checks and outliner. |
| VDI 3805 | yes. Modes sheets, families, performance. Windows sheets, attributes, curve, matrix, projection | yes (top-level) / yes | yes / yes | yes | yes / yes | `window_definitions` is byte-identical with ISO 16757. `projection` module shape matches ISO 16757. Generic checks (editor and viewer) and outliner copies. |
| ISO 16757 | yes. Modes catalogue, product, ports. Windows classes, geometry, ports, sheet, projection | yes (top-level) / yes | yes / yes | yes | yes / yes | `window_definitions` identical with VDI 3805 (see VDI). Generic checks copies. |

## Summary of required actions

1. Move the EN 1992, EN 1993 and EN 1994 workspaces into `🖐️handcrafted/` (or document the modes location as the accepted layout) so the folder check passes.
2. Add viewer handcrafted tests and `🔣️.json` fixtures for DIN V 18599, EN 1997, DIN EN 16798, DIN 4108, EN 1995, EN 1996, EN 1998 and EN 1999.
3. Move the misplaced handcrafted files out of `🎬️scene/🖐️handcrafted/` for EN 1995, EN 1996 and EN 1999.
4. Replace the copy-pasted helpers (EN 1990 and EN 1991; DIN 4108 and DIN EN 16798; EN 1997 and EN 1998; EN 1992–EN 1994; VDI and ISO; EN 1995, EN 1996 and EN 1999) with per-norm code or a shared building-block module.
5. Replace the per-norm generic checks, outliner and properties windows with a shared module, or give each norm its own handcrafted composition of them.
