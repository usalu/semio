# 🔁 FEM Re-verification After the Crash (2026-12-07/08)

## Starting point

- Last boot: 2026-12-06 14:52 (the rdbss.sys bugcheck; see ticket 26/12/07/HARDEN-WINDOWS-WORKERS-AGAINST-REDIRECTOR-BUGCHECKS). The published component was the r19 build of 12-07 02:32.
- Since then, peers changed the plugin framework and FEM 2D Rust heavily, and the TypeScript shell: panel exclusivity, transient panels, and the Escape arbiter.

## Matrix on the r19 component with the live shell (`🗑️generated/full-1207`)

| App | Result |
|---|---|
| 2D | BOOT-HANG: the 2D vite config failed to load (`schema.$defs.Retention` undefined in `owner-checkpoint`). A peer's loader (22:36) landed before its schema (22:41). Transient; a restart served it. |
| 3D | 197 PASS / 4 FAIL / 3 SKIP. `io.import-archive` passes in isolation, as before. Three failures reproduced in isolation. |
| viewer2d | 9/9 |
| viewer3d | 10/10 |

## Regression found and fixed: popups inside panels closed the panel

Two new shell behaviours treated a select dropdown as "outside" its panel:

1. **Escape arbiter** (`🖱️ui/🔨️modules/🪟️window-pane-exclusivity/🟦️.ts`). It stepped aside only for `[data-popover-boundary]`. With a select open inside the Command or Inspection panel, Escape closed the dropdown and also the whole panel.
   - Fix: a new `ESCAPE_OWNING_POPUPS_V1` covers popovers, open select content (`[data-select-boundary]`) and context menus (`[role="menu"]`). The arbiter yields while any of them is open.
2. **Transient panel dismissal** (`🖱️ui/🧱️elements/🖼️Panel/🟦️.tsx`). A press outside the panel root dismissed it, and the select's option list is portalled outside the panel. Picking any option in a command form therefore closed the Command panel, so no command with a select argument could run.
   - Fix: a press inside an open popup layer is not outside. Escape leaves the panel open while a popup is open.

Evidence:
- Probe `matrix-v3/regress-1207-click.mjs`. Before: after picking `Tx`, the form had 0 inputs and the Command panel was closed. After: 4 inputs, execute enabled, panel open.
- Matrix: `edit.combination-delete-term`, `edit.combination-add-term` and `act.addNodalLoad` now PASS (`full-1207/3d-r4`).
- Test: component test cases added to `🪟️window-pane-exclusivity/🧪️tests/🧩️component/🟦️.ts`. The logic was checked with jsdom in Bun (no popup: the panel closes; popover, select or menu open: the panel stays). Vitest could not be run here because Vite resolves the emoji root to `/` when the config lives elsewhere.

## Build on live source

- The native pipeline failed 20 times with `pin-project-lite 0.2.19` (a peer's lockfile) missing from the offline registry cache. `cargo fetch` for the hub workspace fixed it, and the next build succeeded on attempt 1 (00:21) and passed the locals guard.
- That component is published, and the full matrix runs on it in `🗑️generated/full-1208`. The results are added below when it finishes.

## Robustness

- `full-matrix-2026-12-05.sh` retries each editor server start up to six times, freeing the port first and logging the vite error. A transient peer breakage no longer turns a whole app run into one BOOT-HANG.
