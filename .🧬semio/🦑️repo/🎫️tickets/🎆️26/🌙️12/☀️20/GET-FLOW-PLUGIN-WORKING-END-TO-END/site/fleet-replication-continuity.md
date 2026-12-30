# Fleet replication continuity and Flow anchors

Read-only scoped check, 29 December 21:56 UTC. The two reports are present locally:

- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE/g1-m22-replaced-2026-12-29.md` (20,756 bytes) describes 89 replaced edits and their held copies.
- `…/unsent/g1-m22.md` (70,305 bytes) dates its inventory to 06:29 and lists 975 paths absent from the live fleet at that time. The counts are that inventory’s historical observation, not a new scan or current reconciliation.

Self mesh status `20261229T215624687Z-34540-bvy4gd` reports a live replica, `rebaseline:true` and `resynced:false`; its `sync` field is null. The local `.cache/f/boot/rebaseline.json` exists and records `remote-rebaseline` (`20261229T215652894Z-39854-xuro6q`). These support an active receive-only/rebaseline condition, but do not independently establish a separate current send-switch state. The visible fleet report `report-2026-12-28.md` states m22 sends nothing and receives; its observation is historical. The status route executed the status gate and returned its standard gate notice; no inbox operation was invoked.

The held snapshot path `/Users/ueli/.l/3f08/c/d5b4f285d53e` and the retained Flow lane `pd29490` exist. The lane metadata still records origin `280ddd642b6d7d0d5987a887cc9c55e033d673b0f60d3dfde44ecbc9758447a1` and hold deadline 22:09:31.234 UTC (`20261229T215602290Z-30477-us22ro`); existence alone does not independently prove a live claim or all stored bytes.

Three targeted current live files matched the corresponding d5 source byte-for-byte on the read:

| Owner | SHA-256 |
| --- | --- |
| `🔌️plugin/🌐️browser-bundle/🏗️materialization/👓️local-site/🟦️.ts` | `ad0a1cd07017487303e9464efd36547ffb6932d1a24c659238b5a0c1d01efefd` |
| `🔌️plugin/📦️model/📸️local-site-proof/🧊️held.ts` | `27f7ef0ef5c49aa5719c93cebcb434a9fe17a499c2dec23856374f56e3975cd1` |
| `🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-site/🟦️.ts` | `253471038ba283f89ccd93b3b8cb0b1f9a6bc1f098b0a9cd43543e04cd26d7ac` |

The ticket’s held-group and model-generation tests and both capacity-runway reports remain present (`20261229T215706721Z-42695-jzm339`). These selected anchors do not prove complete d5 integrity, current worktree/fleet equality, all current changes preserved, or eventual publication. Treat receive-only work and listed divergent or replaced material as requiring later individual custody review; the inventory does not authorize bulk restoration or release. No restore, restart, publication, inbox acknowledgement or bulk operation was performed.

The available local source fixes were rechecked at 22:30 UTC with a reusable read-only anchor comparison. Fifteen reviewed live files and five separately selected component-cut files matched documented preflight SHA-256 values, including the serial site owner, XLSX/causal repairs, keyboard and localization fixes, Worker probe and current compiler-runway tooling (`20261229T223003590Z-69513-9ey01e`). The closed [anchor input](flow-current-anchors.json) is validated by Ajv and checked by [the exact-file reader](flow-current-anchors.ts). It takes the retained component checkout path. This scoped check can detect incoming replacement of a selected source; it supplies no publication authority or proof for the complete live tree, Fleet transfer or emitted assets.

The current exact Flow source and the guarded idle lane were independently renewed to 22:54:21.143 UTC (`20261229T222421035Z-18253-cdfyn4`, `20261229T222427908Z-19435-5y4t2j)). The earlier owned holder alone was closed after verification; the existing native capacity request remains in place.
