# FEM Rust revert audit and restore (2026-12-12, agent14)

Method: every `.rs` / `Cargo.toml` in the worktree compared (CR-insensitive) with `C:\t\sync-backup-2026-12-11\*`, `C:\t\precrash-backup-2026-12-11`, `C:\t\rpw\mine` and `.cache/f/lost/*`. Backup mtimes only tell content time for `lost` copies (they keep the displaced file's mtime); `sb`/`pc` copies are judged by content and by the reports in this ticket. Bulk-publish window = current mtime 12-11 22:55-23:02. The 2D/3D feature probes you listed (`no_refresh`, `fem_interaction_scope`, `bounded_one_shot_reduce`, `from_fault`, `retained_clone(bitwise)`, `retire_cold_run` in `retirement/*`) are all still present; the reverts were elsewhere. Current copies of everything touched were saved first under `C:\t\sync-backup-2026-12-11\agent14\<path>`.

## Restored (confirmed reverts)

| File (under C:/semio) | Current before | Restored from | Evidence |
|---|---|---|---|
| `🧰️framework/🔨️modules/🛂️manifest/🖼️view-model/🦀️.rs` | 12-11 23:02 = fleet head (19:40 wasm version, throwaway projection in `is_*_projection_of`, drop-guard panic) | `agent10/` copy (17:41 field-by-field version, `shares_host_context_with`) | `fem-ordered-map-retire-panic-2026-12-11.md` lines 7-8 name this exact fix; `agent10` audit mislabelled it stale |
| `.../🛂️manifest/🧪️tests/🔬️window-view-context/🦀️.rs` and `🧫️fixtures/.../🔣️.json` | 3 tests, no `projectionMutations` | `sync-backup` copies (5 tests) | the 21:43 report ran 5 window_view_context tests |
| `.../♻️retirement/🔗️arc-custody/🔒️sealed/🦀️.rs` + `🧪️tests/🦀️.rs` | 22:56:03, `SharedIssuer` carries 5 fn fields | sync-backup 12-10 20:22 / 20:31 (`SharedIssuerTable`, one `&'static` pointer) | `persistent-branch-boundary-law-2026-12-10.md` line 12 |
| `.../♻️retirement/🪞️shell/🦀️.rs` | 22:56:03, `ShellCursor` lacks `chain_work_ceiling` / `retire_cold_run` forwarders | sync-backup 12-10 15:39 | `fem-retire-coalescing-2026-12-10.md` lines 6-7 (ShellCursor listed) |
| `🌎️hub/🧩️compositions/🏗️fem/🦀️.rs` and `📦️packages/🦀️rust/Cargo.toml` | 22:56:04, `page_ingress_tests` mod and 4 dev-deps gone though `🧪️tests/🔬️page-ingress/🦀️.rs` exists (edited 12-11 10:39) | sync-backup | `fem-page-ingress-copies-2026-12-10.md` |
| `.../🧷️command-routes/📥️staging/🧊️reserved-routes/🦀️.rs` | 23:01:38, old latest-wins design (interaction verbs through pending table) | lost `1797026412343` (12-11 17:40:33): interaction verbs run inline in the dispatch turn | `fem-inline-one-shot`, `fem-dead-interaction-jobs`; wasm check passes with it |

Tried and rolled back (my mistake, now equal to the pre-restore copy again): `🕹️interaction/🧭️topology/🦀️.rs` and `🖼️render/📥️staging/🧭️interaction/🦀️.rs` from lost 12-11 05:05/05:07 (older than the 17:40 route file; missing `INLINE_INTERACTION_MAX_*` and the identity-authority signature).

## Compared, current is correct or newer (no action)

`⚛️reactor/🪟️surfaces/🦀️.rs` (current = displace_arc version, `agent10` copy is the older try_unwrap one), `surfaces/native.rs` (= lost 12-11 05:01), `👷️job/🦀️.rs`, `🏛️reserved`, `completion-and-owned-context` (the one-shot inputs live in `🧾️bounded-proof...` now), part-5/6/7 contract tests, `scenes/📜️doc`, `world3d-unit`, `render-plan-validator`, `surface-carriers`, `app-window-kits`, `original-batch-abort`, `command-routes`, `continuation/🎟️origin` (backup carries a debug `eprintln!`), 2D `🧪️tests/🔬️unit`, `host-capacity eta` (comment only), all `sb` copies dated 12-10 against 12-11 current. These differ only because backups hold older design or comment edits.

## Skipped on purpose

| File | Reason |
|---|---|
| 2D `🧪️tests/⏱️command-cost/🦀️.rs` | Two peer versions, lost 12-12 01:59 and 02:15 (`wind-down` phase merge, maintenance-label assertion) were displaced by the 23:00 head, while the current file carries the playback agent's `PLAYBACK_STEP_CEILING` and a `close` phase. Two live designs: needs a manual three-way merge by the playback/settlement agents. Not touched. |
| 2D `🎛️play-app-editor`, 3D `🖥️play-app`, 3D `command-cost`, `🧱️record/*`, `retirement/🎮️controlled`, `🦀️.rs`, `🛤️frontier` | modified after 01:00 or being edited by peers right now |
| norm / draw / raster / stdio plugin and framework-value `lost` copies (about 60 files, dated 12-09..12-11, from other machines' displacements) | not FEM work; current is the fleet head; no sign of a today-bulk revert |
| `🌎️hub/Cargo.lock` | not Rust source, but it had an identical duplicated `semio-s-artifact-stdio-xlsx-base-workbook-source` stanza (mtime 01:20) that stopped every hub cargo command ("specified twice"). I removed the second copy (13 lines); original in `agent14/🌎️hub/Cargo.lock`. |

## Verification

- `cargo check --offline -j 3 -p semio-hub-fem-component --target wasm32-wasip2` (lane `C:\t\rr`, overrides as specified): rc=0.
- 2D `editor_app` (`-p semio-s-artifact-fem-2d-editor`, run in the 2D artifacts workspace, `-j 2`): 158 passed, 0 failed, 746 s. This includes the new 2D publication-label assertion as it exists in the file now.
- Disk hit 0 free twice (os error 112); I deleted my wasm target and `debug/incremental`, so later builds ran with `CARGO_INCREMENTAL=0`, debuginfo off.
