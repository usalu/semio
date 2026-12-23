# 🌳️ Live tree: coherence and compilation (state 2026-12-23 21:07)

## Verdict

**The live tree does not compile yet, as far as proven.** Six fleet checks of `semio-os-mcp` from live content failed, each one further than the one before. The last one (18:31) reached `semio-os-store-replay`; its one error is corrected in live, but round 7 has not run. No plugin crate of live has been checked.

**The build copy (`.cache/native-mcp/src`) is a different source.** There, all 50 plugin packages of the wave pass `check` for wasm32-wasip2 (21:08). See the last section. That says nothing about live.

## Compile rounds of `semio-os-mcp` (fleet, `cargo carried`)

Source of a round: live, from round 2 on plus the published files still queued here, clean merges and `fixes-manual.json` (`prepare-round.sh`).

| Round | Stopped at | State |
|---|---|---|
| 1, 17:19 | `semio-os-channel-archive`: undeclared crate `semio_framework_replication_ids` | manifest was still queued, in the snapshot since round 2 |
| 2, 17:30 | `HISTORY_NOTICE_LABELS` 14 against 16 entries | corrected in live |
| 3, 17:49 | `🚧️turn-verdict` file missing | 9 files of g1-m01, **only in the snapshot** |
| 4, 17:56 | `semio-framework-job`, 3 errors (injection names, `🏭️construction/🦀️.rs:95`) | corrected **only in the snapshot** |
| 5, 18:07 | 6 `MutationLeaf` errors | fault of the snapshot: `📋️build-owners.json` was not copied |
| 6, 18:31 | `semio-os-store-replay`, `🧬️supersession/🦀️.rs:35`: a local name hid the parameter `refusal` | corrected in live |

Open in live itself: the two "only in the snapshot" rows, the queued files, and two gaps in `Cargo.lock` (`blob-port`; `plugin-instance-render` to `pack-json`).

## Checked statically

| Check | Result | Tool |
|---|---|---|
| Cargo manifests (members, path dependencies and package names, workspace dependencies, features, targets) | 5,685 manifests, 295 workspaces, 0 findings (16:46) | `live-manifests.py` |
| Files behind `#[path]`, `include!`, `include_str!` in framework and hub | none missing in non-test code; the test files below are missing | `missing-mounts.py` |
| Newest published version against live | 645 older, 617 own content, 35 absent (14:50), falling while the replica catches up | `journal-index.py` |

## Changed in live

| Path (shortened) | Why |
|---|---|
| `🎠️kernel/📜️history`, `📦️packages/🦀️rust` | `history_head_edit_id` was called by the history view and MCP history but defined nowhere |
| `🧾️action-arg-definition` | `ActionArgDef::hidden()`, called by a test |
| `🌉️mcp/…/🔁️exchange-turns` | `read_child_heads` visible to `artifact_app_frames` |
| `ProgramBridge/…/🧳️wasm-program-exchange` | `gateway_exchange`, called by `handle-doors.rs:103` but not defined there |
| `Shell/…/⌨️keyboard:739` | palette chord uses `args_require_staged_form` like its siblings |

Five test files that were never published, restored byte for byte from their authors' machines with the read-only mesh verb `read` (`mesh-fetch.py`): hub `🛰️offline-peer-laws` (g1-m10), fem 3d `📥️geometry-import/🧪️tests` and `surface-source.json` (g1-m05), plugin `cadence.json` (g1-m07, same meaning as the g1-m05 version), wgpu `canvas-raster-transport.tsv` (g1-m06).

Per file decisions: `live-tree-framework.md`, `live-tree-renderer-hub.md`; open: `live-tree-plugins.md`, `live-tree-norm-stdio-wfc.md`.

## Still missing on every machine that answered (test code only in framework)

g1-m08, g1-m09 and g1-m19 did not answer. Full list: `🗑️generated/live-tree/mesh-fetch.log`.

- value: `♻️retirement/🔗️arc-custody/📦️original/🧪️tests`, `🧳️owned/🧳️original/🧪️tests/own-recovery.json`
- pack json `📄️string-token/🔣️.json`; dsl `🎟️work/🧪️tests/📥️bank` (two places)
- ui wgpu `📤️staging/🧪️tests` (3 files), `funded-scene-turn.tsv`; Scenes canvas2d (4 files)
- plugin `projection-birth.json` (g1-m22 published it 22 Dec 21:15 and deleted it 21:24)
- energy `🧰️leaf` (28 references), `🧰️law`, `🔗️root`; stdio ifc `🧪️laws-1` (3 files), dwg `🏷️written-dialect`

## `age_chunked_read` is called again (15:49)

An edit of ours that live had lost. The call now stands in `🔀️plugin-exchange` after both branches of a decoded command, so it runs once per dispatched command. The build copy has it inside the branch that editor commands (`Command`) skip, so there the commands that change the document do not age a held read: take live's place when syncing.

Law: `a_chunked_read_nobody_continues_ages_out_through_the_real_exchange` in `📦️document-archive-commands/🧪️tests/🪪️documentless`, fixture `🧫️fixtures/⌛️chunked-read-ageing/🔣️.json` (a quiet read, a continued read, editor commands). Parsed, not compiled, not run.

## Imports compared with the compiling copy (15:55)

`live-uses.py` lists undeclared crates and imported names that no reachable crate mentions; run on live and on the build copy, only the difference counts. For `semio-os-mcp` and the 596 crates below it the difference is empty. It does not check types, signatures or method names.

Gateway plus all crates of `crates-plugins.txt` (1,919 crates with everything below them, repeated 15:59): no real difference. The one hit, `OpQuality` in `semio-s-plugin-flow-brep`, is a false alarm: `📐️brep/📸️representation` re-exports the contract crate as `contract`, which defines it since 20 December; the script does not follow a re-exported crate. The same blind spot can hide a real error behind such a re-export. (Void: a first plugin comparison at 15:55 compared live with itself.)

## Live against the fleet (16:48)

Two different groups, which earlier numbers in this report and in my messages mixed:

1. **Waiting: 2,122 files** published in the last 30 hours that the replica here has not applied, 1,399 of them for 1 to 2 hours. Largest: remodel 582, os modules 388, `🧊️3d/📐️brep` 279, flow extensions 195, procedural 164, stdio 127. The queue grew from 1,065 (14:36) to 2,442 (16:46) while the status shows 0 applies: blocker g1-m14-487. Until they arrive, live is an older state of these areas than the fleet's.
2. **Different: 487 files** whose newest published version is older than 30 hours. din16798 (217) is on purpose: `report-D.md:636` restored the state from before a rollback of 17 December. en1998 (134) and the shell tests (75) were not traced one by one. The replica refuses restored texts as older versions, so they do not reach the fleet: **a worker checks din16798 in its rolled-back state, not in ours.**

Two groups that live already mounted while their files were still queued were placed by hash (`apply-group.py`): `🪞️config-followers` (4 files, g1-m18) and the crate `🫙️blob-port` (5 files, g1-m21). Without the second one no crate of the root workspace loads.

## How the checks run

`repo fleet run cargo check` never got a replica cut young enough (blocker g1-m14-179). `cargo carried` sends a folder instead and works. Workers used: g1-m13, m15, m21; g1-m02 stalled twice without compiler output, cause not proven.

## Tools

`prepare-round.sh <label>` builds the snapshot and sends the gateway; `round-errors.py <label>` lists its errors. `wave-check.py` runs the plugin wave, `wave-errors.py` and `wave-fresh.py` read its logs, `wave-watch.py` follows requests that already run. `fleet-sweep.py` is superseded. `copy-only.py` and `copy-edit.py` compare the build copy with live by origin.

## Off limits: the head record work of the store agent (starting session)

Unfinished on purpose, parse-checked only. Never restore an older version; send compile errors as text to the starting session.

- `💻️os/🔨️modules/📡️spr/📜️history`: REC_HEAD 0x46, `encode_history_sealed`, `HistoryAppender::append_head`, `history_head`, schema `📇️head`, fixture `📇️head-record`
- `🧰️framework/🔨️modules/📡️replication` (format): `SprWriter::pending_chain_hash`
- the `🔁️fold` files of both modules; soon `🏪️store` (write on save, read on open)

## FEM: state of 15:20 to 15:50, superseded

**Later:** the reduced files did not compile either (✏️draw-solid). A separate agent of the starting session corrected fem in the build copy; its check there passed at 20:47 (reported by the starting session). Whether that correction is in live is not checked.

### Cause and owner

Live, like the commit, holds the callers of the 3D adaptive and ToolRun analysis but not their definitions:

| Missing | Used at (below `🏗️fem/🗿️artifacts`) |
|---|---|
| `semio_s_fem_mesh::MeshBuild`, `MeshBuildStage` | `🧊️3d/…/🧵️session/🦀️.rs:9-10`, `🎞️visual-job/🦀️.rs:15-16`, `surface-mesh.rs:374` |
| public `World3dSnapshotStore`, two-argument `world3d_snapshot_begin` | `🧵️session/🦀️.rs:50`, `🎞️visual-job/🦀️.rs:54`, `📄️page-job/🦀️.rs:112,210,539,590,641` |
| `linked_window_transient` | `🧊️3d/…/🖥️play-app/🦀️.rs:765`, `◻️2d/…/🎛️play-app-editor/🦀️.rs:798` |

**Owner: g1-m05**, whose replica has published nothing since about 18 December. `report-F.md` says these names were "never defined anywhere"; the mesh types and the public store do exist there (read-only comparison, `peer-tree.py`, `peer-own.py`, `peer-merge.py`). They belong to an unpublished development line in the fem and scene folders, about 1,600 files with content that is in no commit and no published version:

- trial merge outside live: 1,042 files apply, 163 new, 15 merge, 394 conflict (618 hunks)
- it changes the persisted snapshot (`footprintVertexIds`, `analysis`, `mesh`) and makes the 3D snapshot store an explicit argument, so `♾️infinite/🌍️world` has to change with it
- `linked_window_transient` was not found in the folders read

Not brought into live: it is another machine's unfinished work with a schema change.

**Decided by the starting session (15:45): live takes the reduced files of the build copy.** Done 15:50: seven files replaced (`🧵️session`, `🎞️visual-job`, `📄️page-job`, `🚀️session-api`, `🔌️json-io-and-arg-helpers`, both play apps). `📸️snapshot-preflight` keeps live's text, which already has the `case.id` fix. The replaced texts with paths and sha256 are in `fem-g1-m05-line/`. The other `.rs` and `.toml` files below both fem folders were identical in live and copy.

**Missing in FEM until g1-m05 publishes its line** (blocker g1-m14-581):

1. 3D surface export frames
2. the analysis ToolRun entry (2D and 3D)
3. 3D geometry import
4. the per-solid quality report

The 3D session unit tests still name parts of the full line, so FEM's test build stays red; its library build is what this change is for. Not compiled yet.

## Plugins, norm, stdio, wfc

- bim: `🪜️copy-elements-to-storeys` (6 files) restored from g1-m15; its missing mount broke the non-test build of `…-bim-model-mut-any-179`.
- energy: 31 test files point to the moved helpers. stdio ifc `🧪️laws-1` (5 paths) and dwg export test (1 path) corrected.
- iso16757: three editor files no longer call framework methods that do not exist; `📤️step-output/📬️publication.rs` is unmounted, not deleted.
- So energy and stdio no longer belong to the list of missing files above.

## Plugin wave from the build copy (wasm32-wasip2, `check --lib`, prototype)

All 50 pass (21:08), no known error. 49 were checked here, fem by its own agent. "Pass" means the package's component crate was compiled by `check`; it is not a linked component and no test ran.

- **Pass:** sourcing, draw, norm-eurocode, stdio-bim, space, layout, stdio-binary, playbook-module-procedural, process, stdio-media, stdio-image, stdio-cad, vcs, stdio-mesh, lowpoly, demonstrator, block, puzzle, cad, remodel, energy, raster, wfc, playbook, norm-eurocode-structural, flow, forms, bim, gis, architect, trinity, imperative, procedural, fem (by its own agent), norm, writer, mathematical, reasoning, sequence, dag, note, animate (g1-m13), stdio-semio, norm-energy, stdio-text, stdio-office, stdio-pdf, shooting, stdio, norm-eurocode-materials (g1-m15)
- The results come from two sources, `f0aac02c6ee0…` (18:32) and `a1daa1b871d3…` (20:01), which differ in 8 files (process, locks, Note descriptor); `process`, `sourcing` and note were checked with the later one.
- `process` failed at 19:21 (the hub used `SemioMembers` instead of `Process3dMembers`) and passed after the correction at 20:09.
- Still to do at the end: `fem` and `process` from the final frozen source of set 2.
