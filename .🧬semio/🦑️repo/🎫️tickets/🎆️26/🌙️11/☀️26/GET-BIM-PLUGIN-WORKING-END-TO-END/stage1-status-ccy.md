# 🧭️ First stage of the version after next, in `~/.frz/ccy` (cloned from closed `ccx`, 2026-12-24)

Rows of `open-rows-after-ccx-1224.md`. No entry counts as done until all four columns are yes. No cargo yet.

| # | Entry | Lane | Written | Read by a second agent | Compiled | Seen in the browser |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | Crate split | 0 | yes | yes (one manifest defect fixed) | no | no |
| 1 | Temporary dimensions | B | partial (plan view; joined walls now stretch on move; typed lengths and end drags do not) | yes (six defects fixed; the last three changes not re-read) | no | no |
| 3 | Calculated schedule columns | A | yes, totals say what they leave out | yes (incl. the totals correction) | no | no |
| 4 | View graphics in 3D | C | yes (not in the read-only viewer; windows with different looks rebuild each other's meshes) | yes (one defect fixed) | no | no |
| 6 | Project units everywhere | B | partial (some panels, room tags, detailing options left) | yes (two defects fixed) | no | no |
| 9 | Large coordinates | C | yes | yes (two defects fixed) | no | no |
| 12 | North arrow | D | yes (layout room included) | yes | no | no |
| 15 | PNG and JPEG export | D | yes | yes (no defect in the additions) | no | no |
| 13 | New project from template | E | yes (templates lack sheets, schedules, view templates) | being read | no | no |
| 14 | Load types from a file | E | yes (type property sets and classifications not copied) | being read | no | no |
| 2 | Wall profile edit (after the above) | A | partial (straight walls; energy surface polygon stays rectangular; tool and IFC paths untested) | yes; the last two fixes not re-read | no | no |
| 11 | Colour-fill and symbol legends, area plans (after the above) | A | yes (partial: legend not movable, no IFC mapping, totals cover the whole view) | yes (two defects fixed) | no | no |
| 18 | Sun path and shadows (second round) | C | yes (shadows on one flat plane, not merged; no viewer plan diagram) | yes (one defect fixed; plan shadows cached, 3D shadows not) | no | no |
| 27 | OBJ, STL and COBie export (second round) | D | partial (COBie 8 sheets only, OBJ without materials) | yes (one defect fixed; progress and cancel added, not re-read) | no | no |
| 16 | DXF model import (second round) | E | yes, with doors and windows (no preview) | openings being read | no | no |

Faults that round 5 finds in `ccx` come first and are carried over to `ccy`.

## Queued after the stage-one readings

- Create commands with a type that only the Library panel reaches (found for foundations): give each menu and tool options like walls and doors; with a type present the tool offers the choice, with none it brings the default type itself. Report the list of affected tools to the coordinator.

- Recount the SQLite test expectations in `ccy` (new tables from the lanes), by the method of `sqlite-counts-1224-ccx.patch`.
- Carry over from closed `ccx`, after integration: `tree-reveal-ccx-1224.patch`, then `tree-reveal-review-ccx-1224.patch` (size-gate splits and locks), then `section-box-ccx-1224.patch` (3D picking, drawing, drag; `ccy` already rebases these, so merge by reading).
- Integration: manifests and registries done (`integration-ccy-1224.md`); pending after the memory pause: lock fill and check (13 new packages), crate sizes, feature-loss rerun, backup of `ccy`. Reveal patches applied to `ccy`; section-box patch being merged by reading.
- Library-only create tools: component and curtain-wall door fixed (`library-tools-ccy-1224.md`); being read, default materials being added. Units leftovers being finished.
- Done after the pause: backup `ccy-20261224-1527.tar.gz`, locks clean, sizes within limits (fullest 92%), feature-loss 0 missing, Library-only create tools, units leftovers. Running: SQLite in step, dimensions (joins, curved), DXF doors/windows.
- Known in closed `ccx`, left there on `bim-live`'s word (test only): 101 SQLite decimal roles in 26 tables have no fixture witness, so the TypeScript law "original script independently inspects eleven words" should fail. No `ccx` patch was written; the fix is in `ccy` (`sqlite-ccy-1224.md`). The counts drift already fixed in `ccx` is `sqlite-counts-1224-ccx.patch`.
- To apply to `ccy` last, after all agents: `early-cutoff-1224-ccy-reviewed.patch` (bim-perf; rooms and envelopes). Keep it removable alone by reverse patch; its laws go first in the compile groups.

## `ccy` closed until the compiler has spoken

- Command audit (`audit-commands-ccy-1224.md`): small gaps fixed and read, large ones listed. Typed lengths and end drags stretch neighbours. `bim-perf`'s space-move fix carried over.
- Locks clean, sizes within limits, feature-loss 0 missing, 338 changed `.rs` files parse. Backup `ccy-20261224-1616.tar.gz`. `compile-groups-ccy-1224.md`: 107 changed, 655 affected, 11 batches.
- Open: curved walls butting an end-edited wall do not follow; rotate does not stretch; the generated hub component manifest still names the sweep in the old German word until regenerated.

## Patches beside `ccy` (not applied; after `ccy` has compiled, in this order)

- `undo-names-ccy-1224.patch` (13 files, 7 in the framework; `undo-names-ccy-1224.md`)
- `choices-ccy-1224.patch` (17 files, 6 in the framework, lock lines included; `choices-ccy-1224.md`)

Both read a second time, neither compiled. Working copies `~/.frz/ccy-undo` and `~/.frz/ccy-choices`.

## Typed-number reader (`numbers-ccy-1224.patch`), resting point 24.12. 21:03

Patch beside ccy (61 files, 10 framework), made from `~/.frz/ccy-numbers`; report `numbers-ccy-1224.md`. Second-read in part, NOT compiled. Not yet done: apply check on a clean copy and against the choices/undo patches; live port is core only (`~/.frz/ccy-numbers-live/{base,new}`, no patch yet: set-field, other commands, prefills, status preview missing); framework number controls (Stepper, Slider, number input, wgpu) still dot-only.
- 24.12. 22:10: undo-names, choices, numbers apply in that order on a throwaway copy of ccy without rejects (textual only; no file shared by choices and numbers); BIM crates then 359, none over limits (fullest 251,092 bytes). Live core patch `numbers-live-core-1224.patch` (23 files) passes a dry run on live, not applied. The live port is incomplete (list in `numbers-ccy-1224.md`).
- Resting point 24.12. 22:13: `numbers-ccy-1224.patch` (61 files) current, second-read (fixtures, oracle diffs, shell law unread), not compiled. `numbers-live-core-1224.patch` remade (33 files), dry run on live clean, NOT applied and not ready: German prefills stay dot-form (changing a shown 1.125 is refused as ambiguous), no status preview, route/place words and section offset dot-only, typed-line laws not ported.

- 25.12. 00:35: `undo-names`, `choices`, `numbers` (remade, 62 files) APPLIED to `~/.frz/ccy` in that order, no rejects; 359 BIM crates within limits, locks clean, 65 changed Rust files parse; combined second reading done (one label fix in ccy). Not compiled.
- 25.12.: `point_in` in ccy now refuses English `1,000` as a point (found by the live second reading; in ccy only, not in the patch file). Live patch `numbers-live-core-1224.patch` (49 files) second-read, dry run clean, NOT applied, not compiled.
- 3D placement faults and framework number fields: `placement-3d-causes-1225.md` (ccx: surface pick for window/door/void; ccy: plus wgpu host and opening drag), `numbers-framework-fields-1225.md` (ccy), second reading `second-reading-1225.md`. None compiled; `semio-os-infinite-world-interaction` is at 255,644 of 262,144 bytes.
- 25.12. 21:25: rows 12, 13, 13b, 14 as patches beside ccy (`rows-12-14-ccy-1225.md`), not applied, not compiled.
- 25.12. 22:10: rows 15 and 27 added as patches; order for all in `rows-ccy-1225.md` (replaces rows-12-14).
- 25.12. 22:35: rows 6 and 1 added as patches (`rows-ccy-1225.md`).
- 25.12. 22:57: eight patches read by fresh agents and remade; row 1 measures faces; new open-rows list `open-rows-ccy-1225.md`.
