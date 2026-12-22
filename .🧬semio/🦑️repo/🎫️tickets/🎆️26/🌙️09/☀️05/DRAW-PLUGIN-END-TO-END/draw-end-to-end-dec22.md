# 🖍️ Draw plugin end to end — 2026-12-22

## Result

- Fresh source-cut playground (`repo ./📜️script.ts dev playground draw react prototype --source-cut`, cut `94b52c890c65`) builds and serves.
- Editor browser acceptance (`✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🟦️.mjs`) — run `acc-dec22d`: **en 13/13, de 13/13, zero errors** (boot, blank, example, copy, paste, rectangle, undo, redo, persisted, export PDF, reload).
- Manual check in the browser pane: the Demo example renders; copy, paste and cut give no console error and no guest panic.
- Draw browser helper unit tests: 4/4 pass.
- Viewer journey: see `draw-viewer-journey-dec22.md`.

## Fixes

| Problem | Fix |
|---|---|
| Every playground launch exits 75 on the missing export `preparedWgpuRequestSelectionV1` | Added it to `🧰️framework/.../🎮️playground/🧊️wgpu/📋️selection/🟦️.ts` |
| Guest E0004: `ArchiveMedia` not covered | Draw editor `📬️completion/🦀️.rs` routes `ArchiveMedia` through generic bounded retirement, like Genesis |
| Paste/cut panic in `PendingLatestWinsCommand::drop` | Admission `close_authorities` / `authorities_are_empty`; latest-wins publication reinserts the pending command when retirement is refused (`draw-latest-wins-drop-routes-dec21.md`) |
| Stale `app.draw.` command prefix in browser test | `🎛️commands.test.ts` reads ids from fixture `exportCommand` (`draw-selector-fixes-dec21.md`) |
| Frozen operations catalogue missing the fleet mesh `lost` verb | Regenerated `🗜️runtime/🔣️.json` (`repo-install-catalogue-drift-dec21.md`) |
| deps-browsers capture refused ajv path | Removed the dead ajv import from `🗿️taxonomy-validation/🟦️.ts` (`deps-browsers-capture-path-dec21.md`) |
| Uncaught `ImageDegradedErrorV1` made `repo run` fatal when disk was over the floor but under the image reserve | See `cache-image-degraded-continue-dec22.md` |
| Intermittent `setCamera` `dispatch-failed / interactive-job.cancelled` (de, once) | See `draw-setcamera-cancel-dec22.md` |

## Open, owned elsewhere

- `repo run repo-mcp:install` is blocked: `🎛️dashboard/🦀️.rs` declares the missing module `🎛️console` (ticket `26/12/20/UNIFY-FLEET-DASHBOARD-MODES-AND-NATIVE-APPS`, blocker `g1-m10-607`). The repo cargo / test-rust lanes stay refused until then. The Rust changes were checked by the full guest build (915 units, exit 0).
