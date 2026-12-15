# ✏️ ws13 fork C: 3D editor commands and UI for continuum loads, thermal loads, settlements and springs (2026-12-14)

Root: `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor` (`EDITOR`), `🧵️session` untouched (fork M).

## Commands (new folders under `EDITOR/🎮️commands`, appended to `app_commands!` so old ordinals stay)
- `〰️add-face-load` (`solidId, face, fx, fy, fz, caseId?`; `face_count(solid) = 2 + outline + holes edges`; refusal `fem3d.face-load.face-unknown`)
- `🔘️add-point-load` (`solidId, x, y, z, fx, fy, fz, caseId?`; `inside(solid, [x,y,z])`: extrusion range via `axis.from_world`, even-odd footprint, holes excluded, boundary counts; refusal `fem3d.point-load.outside`)
- `🌡️add-thermal-load` (`solidId` xor `elementId`, `deltaT`; `fem3d.thermal.target`, `fem3d.thermal.alpha-zero`)
- `⏬️add-prescribed-displacement` (`nodeId, dof, value`; `fem3d.prescribed.unrestrained`)
- `add-support`: `springTx|Ty|Tz|Rx|Ry|Rz` (`AddSupport` derives `Default`; `fixed: "none"` means no restrained DOF), `fem3d.support.invalid` via `FemSupport::violation`.
- `patch-support`: the same six `springX` fields plus the overlap refusal; `patch-load`: every field of the five new kinds against the `Fem3dLoadPatch::{Face,Point,Thermal,MemberThermal,Prescribed}` variants fork P2 owns; `remove-selection`: loads of removed solids, members and nodes, and prescribed loads whose DOF no remaining support restrains.
- Shared refusals: `fem3d.load.invalid`, `fem3d.reference.{solid,element,node}-unknown` (existing table).

## Registration
Root `🦀️.rs` (imports and four rows), `🎮️commands/📦️packages`, `🖥️play-app` (tool contracts, argument parsing, en+de refusal notices next to the mesh ones), `📋️manifest` (command rows with en+de labels, spring args, interactive-job classification, descriptions), `🗃️retained-commands` (tool ids, one-shot ids, publication lanes), fixtures `⚖️declared-verb-examples`, `🧮️action-args`, `🚧️retained-command-limits`, unit surface lists (38 to 42 rows, wire-key list).

## UI
`🗣️terminology` 15 label pairs (face, fx, fy, fz, delta_t, six spring labels, four load kind names); inspection panel (spring number rows on a support, rows per new load kind, load pick rows), artifact panel (labels, dangling checks incl. face index and unrestrained prescribed DOF), `🕹️interaction` (`fem3d_solid_face_point`, glyph anchors), `🧭️gumball` targets. The 3D glyph drawing lives in `🎬️scene` and was already extended by another worker (arrows for face, point, thermal, settlement).

## Tests written
`add-face-load`, `add-point-load`, `add-thermal-load`, `add-prescribed-displacement`, `add-support` (springs, refusals, patch-support spring set/undo/overlap) each with happy path, undo through history and refusal codes; `patch-load` every field of the new kinds; `remove-selection` cascades; unit surface (`every_command`, ids, keys). Registered in `🧪️tests/🔬️app`.

## Status
- `cargo check` of the editor crates (`-commands`, `-panels`, `-interaction`, `-terminology`) and `cargo check --tests -p semio-s-artifact-fem-3d-editor` are green.
- The test run (`cargo test -p semio-s-artifact-fem-3d-editor -- add_face_load ...`) was stopped by a full disk (`os error 112`, volume C: at 0 bytes, shared target dir 59 GB) before any test executed; UNRUN.
- Open: the wire hex of the four new rows and of the changed `AddSupport` row in `every_command_keeps_its_current_bytes` are `TODO0..3` placeholders and the `addSupport` row is the old hex; derive them from the first failing run. The three demo DSL assets still have `supports [id node-id fixed]` without the `spring` record cell (owner: examples/io fork); the declared-verb and demo-based tests need them to load.
