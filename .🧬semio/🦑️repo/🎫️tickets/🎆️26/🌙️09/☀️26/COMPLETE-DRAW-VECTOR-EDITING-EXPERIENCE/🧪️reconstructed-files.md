# 🧪️ Files written here from their callers, not taken from a peer

None open.

## Closed: `🔗️stored-link/🟦️.ts`

Replaced by g1-m21's original (SHA-256 `719b2f6b…`), together with its newer `👷️worker/🫧️blob-transfer/🧪️tests/🟦️.ts` (`a3237584…`) and the
fixture `🔄️sync/🫧️blob-transfer/🧪️tests/🧫️fixtures/🧱️byte-files/🔣️.json` (`b9b81ec4…`). The previous local reconstruction and test are in
`🗃️backup-dec24/`. The tests run from the tree: 12/12, 1/1 (document), 4/4 (folder images).

The reconstruction sorted and removed repeated roots; the original does not. No caller needs it: both transfer walks keep their own sets of
seen blobs, and a folder write that meets an address twice stores it once more, which is harmless.

## Reconstruction by the coordinator: `withOrchestratorCapacityV1` (the author's version wins)

- File: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts`
- Written after the module's existing test (13/13), because the root `📜️script.ts` calls it and none of the 20 origins that answered defines it.
- The caller was published by g1-m02 on 23 Dec 15:07:55 (first put of the root script that contains it).
- When g1-m02 publishes its own definition, take that one and drop this reconstruction.
