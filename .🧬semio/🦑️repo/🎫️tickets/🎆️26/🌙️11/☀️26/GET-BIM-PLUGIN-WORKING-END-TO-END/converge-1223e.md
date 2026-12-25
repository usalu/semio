# 🧭️ Converge 1223e on the live BIM tree

Built in `~/.frz/converge1223/r2` (base `ours0`, ours = copy of live, theirs = `merged`). The live tree was not edited. Nothing was compiled and no test ran.

## Apply order (from the repository root)

1. `patch -p1 < entities-split-live-1223.patch` (not `git apply`: its new files have no git header)
2. `git apply converge-1223e-0-prerequisites.patch`
3. `git apply converge-1223e-1-schema.patch`
4. `git apply converge-1223e-2-io.patch`
5. `git apply converge-1223e-3-editor.patch`
6. `git apply converge-1223e-4-manifests.patch`

**Do not apply `entities-split-after-1223e.patch`**: its content is folded into patches 3 and 4.

Verified on a fresh copy of live: all six apply, the five converge patches with no offset, fuzz or `.rej`.

| Patch | Files | Content |
| --- | --- | --- |
| `0-prerequisites` | 19 | **Extra, needed first.** Files outside BIM: 1223e drawing parsers (DXF, PDF) rebased on live, `hole-bridge` + `hole-exact` triangulation. |
| `1-schema` | 429 | schema, inferences, mutations, tests, fixtures, assets |
| `2-io` | 57 | `🚪️io`, `🖌️render` |
| `3-editor` | 91 | editor, viewer, `underlays` mounted in `entities-core` |
| `4-manifests` | 39 | Cargo manifests and BIM locks, packages, `📜️script.ts` |

The result is no longer `r2/merged`: it is `r2/merged` plus live's `plan-drawing` split, the `entities-core` split and the two splits below. All five were made against live with `entities-split-live-1223.patch` applied.

## Splits folded in

| Split | What |
| --- | --- |
| `commands-core` (ported from `~/.frz/bim-1223e`, `coordination-split-1223e.md`) | 12 command mounts move from the coordination mirror to `semio-s-artifact-bim-model-commands-core`; users import it, no re-export. |
| `layout-tests` (new, `incremental-split-1223e.md`) | storey, outline, wall, curtain, opening and sheet layout tests leave `incremental-tests`; 162 test names unchanged. |

## Decisions while merging

| Where | Decision |
| --- | --- |
| Export notes | Live already had `notes` and `notices`/`with_notices`; no `with_report` is left. `delivered` now sends the file name first (`[report, notice_of]`), so the shell's counted list is headed by the file name. The gbXML retained path is live's. |
| Sheet window | Live's kept layers, with underlays (`layers_under`, `under::sheet_window`). |
| Plan window | Live's layer key plus `with_stand_ins`. |
| `armCalibrateUnderlay`, `armMoveUnderlay` | `[WindowTransient, Presence]` like every live arm command. |
| Sqlite TS schema | Rewritten from the merged `.sql`. |
| Cargo locks | Live's lock plus what the changed manifests need. Written by script, not by cargo. |

## Defects of the first merge (`~/.frz/converge1223/merged`), fixed here

- Both BIM `Cargo.lock` files held unresolved conflict markers.
- `ExportModel` had `locale` twice and `step_original_ifc` took it twice.
- Editor crate `Cargo.toml` declared `-shell` twice in `[dependencies]` and twice in `[dev-dependencies]`; the workspace listed its member twice.
- Label `tags_placed` was declared twice.

## Left out, decide separately

**Tree window reveal** (`1223e/4-tree-window-revealed-after-underlays-1223e.patch`). `merged` carried its BIM half (`TreeWindows::revealing`/`reveal`, outliner way to the selection, library, families, classification), but its framework half is not in live and the patch no longer applies. It is not part of the underlays, so live's code stays. Underlay rows under their view in the outliner are kept. To get the feature, rebase patch 4 as a whole, framework and BIM together.

## Items the wrong base could have dropped

- `IMPORTED_UNLINKED`: **not a deliberate removal.** `ours0` lacked it (the overwritten lines), live has it again, the result keeps it.
- Empty state (`storey_button`), tool group names, workset presence rule: present.
- `column_outline` and five old cut tests: replaced on purpose by `column_sections` and "cut together" tests of `bodies`/`hole`.
- `🚪️io/📤️export/🧾️json` of 1223e: replaced in live by the serializer files; not restored.

## Framework and other parts outside BIM

| Needed | State in live | Where |
| --- | --- | --- |
| DXF drawing modules (`✍️text`, `🌀️curves`, `🎨️styles`, `🔤️code-pages`, `🧩️entities`, `🧱️blocks`), PDF `🌊️stream` | missing; live has a smaller DXF reader | patch 0. `bulged` stays public (`pub use curves::bulged`) because the semio CAD deserializer imports it. Live's `kind_name` change in the old walker falls away with the walker. |
| `hole-bridge`, `hole-exact` (`🔺️triangulation`, `⚖️turn`) | missing | patch 0 |
| Cargo locks outside BIM | missing | not patched, see below |
| Other files of `2-underlays` | in live | none |

Not checked for need by BIM and not included: patches `0a`–`0e`, `5`, `6`, `8` of `1223e` (live has its own `notices` form of `8`).

### Lock entries still needed (regenerate with the repo's lock command after applying)

- `🌎️hub/Cargo.lock` also needs the packages `…-bim-model-entities-core`, `-commands-core` and `-layout-tests` with their edges (`entities` → `entities-core`; dependents of `coordination`'s commands → `commands-core`).
- The BIM workspace lock (patch 4) already holds `entities-core`, `commands-core` and `layout-tests` (written by script, not by cargo); `entities-split-live-1223.patch` alone does not.
- `🌎️hub/Cargo.lock`: packages `…-bim-model-mut-any-193`, `-underlay-commands`, `-underlay-kit` (and `-graph-plan`); edges from `bim-model`, `-bim`, `-shell`, `-v1`, `-viewer`, `-svg`, `-plan-linework`, `-gestures`, `-geometry-values` (`semio-framework-hash`), `-mut-any-190`, `-inferences`. The frozen locks patch also adds edges for `procedural-2d-*`, `space-home-*`, `3d-brep-engine`, `os-infinite`, `os-store-sync-native`, `plugin-guest-contract`, `pdf-mut-family-11`.
- `✏️s/Cargo.lock`: package `…-underlay-kit`; edges for `plan-linework`, `geometry-values`, `pixels-codecs` (`deflate`, `io-base64`), `pdf-mut-family-11` (`deflate`), `3d-brep-engine`, `os-infinite`, `os-store-sync-native`.
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/{🏗️ifc,🧿️semio,📜️docx,📖️pdf}/Cargo.lock`: `deflate` / `hash` edges as above.

### Registry rows

New crates, workspace member and `📜️script.ts` rows are inside patch 4 (paths under `🏅️standards/🔖️1/🪆️subsets/✳️any/`):

| Crate | Folder |
| --- | --- |
| `semio-s-artifact-bim-model-commands-core` | `✏️editor/🎮️commands/🧱️core` |
| `semio-s-artifact-bim-model-layout-tests` | `🧬️schema/💡️inferences/📐️layouts/🧪️tests/🔬️unit` |
| `semio-s-artifact-bim-model-entities-core` (row in `entities-split-live-1223.patch`) | `✏️editor/🧩️entities/🧱️core` |
| `semio-s-artifact-bim-model-underlay-kit` | `🧬️schema/🖇️underlay-kit` |
| `semio-s-artifact-bim-model-mut-any-193` | `🧬️schema/🧬️mutations/🖇️create-underlay-file` |
| `semio-s-artifact-bim-model-graph-plan` | `🧬️schema/💡️inferences/🕸️model-graph/🧭️plan` |
| `semio-s-artifact-bim-model-underlay-commands` | `✏️editor/🎮️commands/🖇️underlays` |

## Crate sizes after the whole chain

`count-crates-two-ways.ts` on live + the six patches: **component** = library build, **test** = test run. Limits 4000 lines / 262144 bytes / 32 files. Cells are **lines / bytes / files**.

| Crate | Component | Test |
| --- | --- | --- |
| `coordination` | 3154 / 174410 / 15 | 3623 / 204226 / 19 |
| `commands-core` (new) | 1096 / 69647 / 13 | 1112 / 70208 / 14 |
| `entities` | 781 / 76778 / 6 | 781 / 76778 / 6 |
| `entities-core` (new) | 2827 / 194966 / 23 | 2827 / 194966 / 23 |
| `incremental-tests` | 497 / 27335 / 5 | 2684 / 162693 / 12 |
| `layout-tests` (new) | 64 / 3450 / 2 | 1691 / 110895 / 10 |

Still refused, in the test run only, all four solved by `split-tests-1223.patch` (not part of this chain):

| Crate | Component | Test |
| --- | --- | --- |
| `v1` | 199 / 11749 / 4 | **5076 / 354865 / 20** |
| `dispatch-context` | 3800 / 223513 / 19 | **5769 / 342559 / 33** |
| `bim` | 3627 / 248465 / 15 | **4379 / 296723 / 22** |
| `gestures-tests` | 140 / 6923 / 2 | **5424 / 327615 / 30** |

`split-tests-1223.patch` was made on an older live tree and needs a rebase on this chain (manifests and `📜️script.ts`).

Also checked statically on the chain: 278 BIM crates, every `semio_s_artifact_bim_model*::` path is a declared dependency, no dead path dependency, no normal-dependency cycle.

## Overlap with `~/.frz/features1223`

It changes 1846 files, these patches 589, **116 in common**. Its base differs from current live in 23 files. Three-way (converged result against features) conflicts where the count is above 0; the list of the 116 comes from the same comparison.

### Manifests, assets and editor files with conflicts
Workspace, package and editor `Cargo.toml`, gestures `Cargo.toml`, schema test `Cargo.toml`, `📜️script.ts`; the three example `.dsl.semio`; `🔮️oracles`; `export-sheets`, `export-model`, `📋️manifest`, `🖍️marks`, `🔄️refresh-scope`, `✏️editor/🦀️.rs`, `🪛️utilities`, `🫧️transient`, viewer terminology; `🌊️world`, PDF sheets, `🗒️notes`; mutate feature and runner.

### Schema mirrors, SQL and wire: same lines changed by both
| Region | These patches | features1223 |
| --- | --- | --- |
| Snapshot and artifact schema (`🔣️.json`, `📸️snapshot/{🦀️.rs,🟦️.ts,🔣️.json}`, `🟦️.ts`) | `underlay_files`, `underlay_chunks`, `underlays` | `pins`, keynotes, styles and more, at the same insertion points |
| Diff (`🔺️diff/{🔣️.json,🟦️.ts,🦀️.rs}`) | underlay patches | same points |
| Mutations (`🦀️.rs`, `🔣️.json`, `🟦️.ts`, `🔗️.graphql` union, `🧵️elements`, `🌊️cascade`) | `mut-any-193`, `underlaid()` | `mut-any-194`, `PinElements`…, `drawn()` |
| SQL `🗄️.sql`, `🗄️schema/🟦️.ts` | 8 new lines, `bim_underlay*` | 32 new lines, `bim_pin`… |
| Sqlite `🦀️.rs` (imports, records, read, write), `🟦️.ts` (4), `📏️cells` (6) | underlays | new tables |
| Text grammar `model-op`, binary protocol | underlay ops, tags 25019… | tags 26023… (no tag collides) |
| Transient `BimPreview` (`.proto`, `.json`, `.graphql`, `.ts`) | `underlay = 4` | `probe = 4` **field number collides** |
| Inferences: `model-graph` (`READS`, kinds, plan, compute), `sheet-layout`, `view-linework/filters`, `plan-linework`, `element-solids/roofs` (5) | underlays, stand-ins, graph-plan crate, bodies | terrain, foundations, roof forms, ceilings |

Also: features1223 splits entities, commands and inferences into `🧱️core` crates; new underlay crates must then depend on the split crates.

### Recommendation: features1223 adapts to these patches
These are smaller (589 against 1846 files), finished and prerequisite-checked. Apply them first, then let features1223 merge live with `features1223-base` as base. There it should: keep both sides of every additive list; move `probe` to field number 5; keep its mutation crates numbered after 193; regenerate the sqlite TS schema and count fixtures from the merged `.sql` instead of merging them by hand; put its split on top of `graph-plan` rather than splitting `model-graph` a second way (`🕸️model-graph/🦀️.rs` moved its kinds region out); re-run the crate size measure.

## BIM crates over 95 % of a limit (2026-12-23, after the whole chain)

State: live + the six patches + the rebased `split-tests-1223-after-converge.patch` + `room-bim-1223.patch`. Closure reader, host `cfg`, limits 262,144 B / 32 files / 4000 lines; `lib`, `testkit`, `test`. **No crate is over a limit in any configuration.** `-bim` is not on this list (test: 174,446 B / 10 / 2,195).

| Crate (`semio-s-artifact-bim-model-…`) | Configuration | Bytes | Files | Lines | What is over 95 % |
| --- | --- | --- | --- | --- | --- |
| `viewer` | lib, testkit / test | 173,485 / 233,238 | 12 / 16 | 2,938 / **3,978** | lines 99.5 % (22 left) |
| `tests-5` | lib / testkit / test | 114,849 / 124,406 / 239,867 | 13 / 14 / 28 | 1,952 / 2,036 / **3,926** | lines 98.2 % |
| `dispatch-context` | lib, testkit / test | 221,346 / 227,052 | 19 / 23 | 3,768 / **3,916** | lines 97.9 % |
| `move-storey` | lib, testkit / test | 210,226 / 222,037 | 14 / 15 | 3,654 / **3,881** | lines 97.0 % |
| `families-tests` | test | 168,525 | **31** | 2,804 | files 97 % (1 left) |
| `spaces` | lib, testkit / test | 212,709 / 220,934 | 13 / 14 | 3,643 / **3,816** | lines 95.4 % |

`families-tests` also mounts the tests of the export commands: the next test file added there hits the file limit.

## `converge-1223e-4-manifests.patch` damages the model `Cargo.lock`

It overwrites `num-traits` 0.1.43, `quick-xml` 0.39.4 and `syn` 2.0.119 with copies of the newer version of each, so the lock holds three duplicate packages and hundreds of edges to `quick-xml 0.39.4` point at nothing. `converge-1223e-lock-fix.patch` (`patch -p1`, after the chain) restores the three packages. The bridge lock is not affected.
