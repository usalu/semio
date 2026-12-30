# Overlay refresh: cost of what changed

Stage `/Users/ueli/.local/share/semio/overlay-refresh-by-change-stage` (no `after`; `stage-run` re-merged onto live after the 00:30 landing). State: NOT ready to hand over, the pool test is not settled.

## Runs

| Run | Where | Result | Cases | Time |
|---|---|---|---|---|
| 14 files | hub | exit 1; 12 files green, 2 red | pool 12 of 13, kept-binding 2 of 16 (error in the oracle) | 962 s |
| kept-binding + pool | hub | exit 1 | 15 of 16 (error in the vector), 12 of 13 | 392 s |
| kept-binding, current text | g1-m11 | exit 0 | 17 of 17 | 456 s |
| pool, control (live text) 1 | g1-m21 | exit 0 | 13 of 13 | 193 s |
| pool, control (live text) 2 | g1-m17 | exit 0 | 13 of 13 | 244 s |
| pool, control 3 | stopped | no result | | |
| pool, this stage, 3 runs on workers | never sent | missing | | |

The 12 other files were green on the hub on the earlier base (`check-group-2c-a-stage`, now live); not run again after the 00:30 merge.

SIGTERM case (limit 2 s): 2.9 s and 12.5 s with this stage on the loaded hub; within the limit in both control runs on workers. Those are different machines, so this neither clears nor blames the stage. The case builds an overlay for the first time, where the change has no effect by reading the code (`replaced` is empty, no folder is kept). That is inferred, not measured.

Types on live after the 00:30 merge: exit 0, 5 changed files, 61 direct importers, 0 new errors, 4 old (`🗑️generated/orf-types-3.log`).

When worker runs are allowed again or the hub is free: `kept-binding` changed only by that type cast; still missing are the pool test on this stage and the 12 other files on the current base. Hub runs need `SEMIO_LAND_REMOTE=never SEMIO_TEST_FILE_OFFLOAD=never` and `ONE_SLOT_RANK=5 python3 -I T/one-slot.py`.

## Where the time goes

Measured = from the `[stage]` lines of 92 stage-run logs below `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/*/*/🗑️generated` (hub under load 40 to 55). Inferred = read from the code, not timed on its own.

| Phase | Journal refresh, 77 runs (median / max s) | Full walk, 15 runs (median / max s) | Cause |
|---|---|---|---|
| record scan | 140 / 522 (71 runs) | 154 / 210 (11) | measured. `landGateListingV1` reads every folder and stats every entry of the overlay (hub p2: 252,424 files, 173,097 folders, 204.9 s, 0 written paths) because the last run left its record open. |
| nested-dependencies | 47 / 150 | 37 / 75 | inferred. Every run writes all workspace links of each top folder's `node_modules` again (about 1,340 links for each of 6 generations) and removes the old ones. |
| manifest-folders | 13 / 57 | 15 / 22 | inferred. Copies manifests into the folders the stage mirrors itself (`✏️s`, `.🧬semio`, `🌎️hub`) and walks every Cargo member of the live `✏️s`; the result is deleted when the kept mirror is put back. |
| land.roots | 9 / 52 | 70 / 113 | walk: measured (`🧰️framework`). Journal: inferred, `🌎️hub` was cloned whole and deleted again. |
| mirrors (`✏️s`) | 0.1 / 119 | 80 / 270 | measured. |
| not printed | about 55 of the 128 s median total | | inferred. Removing last run's top folders (with their links) before the build, restore and proof, journal query, member-link check. |

Full walks: 8 or 9 because the change journal lost events, 4 or 5 because the overlay was new, 3 because of the 6 h age limit.

## Changed

1. A build neither copies nor fills a top folder that the stage run puts back from its kept mirror afterwards (port `replaced`). Proof: whatever the build wrote there was deleted by the restore.
2. A dependency binding first reads: real folder, same scopes, same names, same link texts. If all agree nothing is written; anything else rebuilds as before. No stamp, no time, no journal is trusted, so lost events and clock jumps cannot affect it.
3. A warm build keeps the bound `node_modules` of the root and of the folders it fills anew; the next binding proves them link by link.

Tests: `🚉️land/🪟️overlay/🧪️tests/🔁️kept-binding/` (vector `🔣️.json`, Python oracle `🐍️.py`, `🟦️.ts`): retargeted, deleted and added links, a deleted scope, a link turned folder, a scope or `node_modules` turned link, a tool cache, gained and lost live packages and workspace folders; warm build equals first build; replaced folder.

## Left out, not provable

- Record from the change journal: it watches the live checkout, not the overlay.
- Record from folder modification times: a write in place changes no folder time.
- Full walk after the tests, or spread over runs: the 6 h walk guards against changes the journal missed; moving it would let such a change be tested once more.
- The record scan itself is unchanged until a listing that is provably equal and faster is measured (measured below: `find -cnewer` is not faster).

## Open

Lost journal events cause most full walks; not looked into here.

## Listing benchmark (hub, 29 Dec 11:07, load 65)

Invented tree of 60,000 leaf folders and 90,000 files, one file changed; both listings returned that one path.

| Round | current Node listing | `/usr/bin/find -cnewer -print0` |
|---|---|---|
| 1 | 25.72 s | 20.21 s |
| 2 | 23.66 s | 30.16 s |
| 3 | 25.30 s | 37.02 s |

`find` is not faster here, so the record scan stays as it is. The dependency-binding part of the benchmark was ended by SIGTERM (not sent by this agent) after one line, `before first 8.01 s`; there are no before and after seconds for the change.

## If every refresh compares size, mtime and ctime itself (reading only, 29 Dec; lean-builds' text not read)

The stage rests and must be compared with that text once it is live, before any test. None of the three changes relies on the journal. `replaced` still makes sense: work on a folder that is thrown away is waste however changes are found. Comparing links before writing them still makes sense: it reads the links itself. Keeping the bound `node_modules` of emptied top folders still makes sense only if the new refresh still removes and refills those folders; if it updates them in place, that part (`landEmptyKeepingDependenciesV1` and `stubs`) falls away. My journal-refresh times above describe the old mechanism and are no baseline for the new one. The record scan was not changed.
