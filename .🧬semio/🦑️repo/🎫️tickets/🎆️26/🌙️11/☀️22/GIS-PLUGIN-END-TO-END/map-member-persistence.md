# 🗺️ Does a Map edit survive a reopen in the MCP folder workspace?

## Verdict: saved (by code reading; not run)

Not lost and not refused. But the premise is wrong: `addFeature` does not edit the `drawing` member. It edits the parent document only; `drawing` and `value` are regenerated from the stored parent on the next load.

Paths: `W` = `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace`, `P` = `…/🔨️modules/🔌️plugin`, `S` = `…/🔨️modules/🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync/🦀️.rs`, `G` = `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap`, `E` = `G/🏅️standards/🔖️1/🪆️subsets/✳️any`.

## Path

1. **Guest output.** `AddFeature` returns only parent mutations: `E/✏️editor/🎮️commands/🗺️features/🦀️.rs:221-230`. Its publication lane is `Artifact` only: `E/✏️editor/🕹️commands-and-retained-jobs/🦀️.rs:57`.
2. **Host.** `TransactionCommit` counts as mutating (`W/🔀️routing-and-shell-routed/🦀️.rs:771`), so `persist_folder_guest` runs (`:783`, `:376`).
3. It reads the guest with `ReadDocument` (`:378`; `W/🧩️artifact-app-frames/🦀️.rs:208`), which prints the parent pack and SPR only (`P/⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/🦀️.rs:427`). `ReadDocumentArchive` (`:444`), the read that carries members, is never used here.
4. **Folder.** `write_snapshot_if_current` (`routing:384`, `S:399`) appends one synced event. For an MCP-created artifact `binding.archive` is `None` (`W/🛂️gateway-backend/🧩️artifact-creation-and-routing/🦀️.rs:84-86`), so the event is the pair alone. No member is stored.
5. **Reopen.** `read_snapshot` (`W/🛂️gateway-backend/🔌️plugin-activation-and-bindings/🦀️.rs:248`, `S:354`) returns that pair with no archive.
6. **Guest load.** With no archive the host loads `members: Vec::new()` (`W/📨️plugin-artifact-channel/📂️documents-and-backbone/🦀️.rs:144`, `:152`). The guest mints the missing members from the hydrated parent (`P/🧵️instance/📄️docs/🦠️envelope/📥️staging/🚪️ingress/🦀️.rs:581`, `:608`; called from `…/🪜️maintenance-ladder/🦀️.rs:456`) through `genesis_gis_map_child_pack` (`G/🧩️map-composition/🦀️.rs:164`). The regenerated drawing therefore contains the added feature.

A failed write is reported, not swallowed: `persist_folder_guest` returns `folder.persistence`, which fails the call or marks the commit `refused` (`routing:783-791`).

## Related findings (not the Map add-feature path)

- **Member-only or member-carrying edits would be lost silently in a folder workspace.** The host forwards `child_ops` into `TransactionPrepare` (`W/🧩️artifact-app-frames/🦀️.rs:373`, `:420`) but persists only the parent pair. If the parent pair is unchanged, `routing:382` returns `Ok` and nothing is written. For Map members I found no folder MCP route that does this: the one producer of real drawing/value mutations (`create_region_group_work`, `E/🧬️schema/💡️inferences/🦀️.rs:93`) is used by the hub composition, and the Map inference contract has no commit action (`G/🧠️inference-service/🦀️.rs:8`). Whether other plugins reach it through MCP was not checked.
- **An artifact that already has an archive** (written by another writer): `S:209` replaces the parent pair and keeps the old members. Their ids are stable (`gismap-drawing`), so the load keeps them instead of regenerating, and `drawing`/`value` stay older than the parent.
- **Live session:** `follow_derivable_children` only opens members it does not hold (`P/🧵️instance/🪆️children/📥️staging/🚪️ingress/🦀️.rs:83`), so after `addFeature` the live `drawing`/`value` stores look stale until a reload. Inferred, not run.
- A long-term fix for the first two: persist through `ReadDocumentArchive` and compare-and-swap the whole archive. No patch was written, since the Map verdict is "saved".

## Harness change

- `native-gis-edit-smoke.mjs`: `verifyNativeGisReopen`. On a fresh host: the stored digest equals the edited one; for the Map, inference counts 153 positions, a second `addFeature` forces the new guest to load the stored document, and the count becomes 154.
- `native-gis-reopen-smoke-fixture.json`: expected counts.
- `native-gis-edit-smoke.test.mjs`: accepts the good host, refuses a lost edit, a missing feature and a dropped earlier edit.
- `verify-native-gis-mcp-catalog.mjs`: `--smoke` waits for the first host to exit, then starts a second one on the same folder.

Light tests (Bun 1.4.2): edit 14/14, artifact 10/10, startup 4/4, timeout 5/5, publication 11/11.

## Still needs a real run

- `verify-native-gis-mcp-catalog.mjs --smoke` has not been run. The fake host proves only the harness logic.
- Unproven until then: the fresh guest hydrates the edited SPR and mints the members, and the inference counts 153/154.
- The second host adds one more Map load, which was slow in earlier measurements (`map-load-pacing.md`).
