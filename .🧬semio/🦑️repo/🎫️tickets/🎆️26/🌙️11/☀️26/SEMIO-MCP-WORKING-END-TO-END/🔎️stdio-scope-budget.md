# Stdio component scope budget

## Finding
`semio-hub-stdio-component:component` admitted 1351 owners (budget 1000): edges `selection` 1, `task` 3, `file` 1347.
The 1347 `file` edges are not an inference defect. The stdio component embeds the whole artifact fleet
(`package.metadata.semio.sources.artifacts = ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts`, 30453 files in about 1347 artifact owners);
the project observation lists those files and each file admits its owner ownership-only. The note component reads 888 files
of a few owners, so it stays below the default. The inputs are the real inputs of the descriptor, so narrowing them would be wrong.

## Fix
1. Budget: the admission budget schema says rows are added only from a measured closure. Added
   `semio-hub-stdio-component:component` owners 1450 (measured 1351); every other target keeps the default 1000.
   Test: `measuredStdioBudget` fixture + test in `💰️budget/🧪️tests/🟦️.ts` (python oracle `🐍️limits.py` agrees).
2. Classification: a budget refusal (`scope-budget-exceeded`) was reported as the `internal` "unexpected failure".
   `budgetRefusalOfV1` in the resident `🧯️failure` service reads the verdict (or the first message line after a process
   boundary) and answers the typed refusal `host-graph-scope-budget` (code `unserved`, retry `never`), with English and German texts
   in the resident schema. Test in `🏡️resident/🧪️tests/🧯️failure/🟦️.ts`.

## Build iterations
- build2: past admission (1351 owners admitted); stopped on a transient owner-source read caused by a concurrent edit.
- build3: stopped on another agent's in-progress warden refactor (missing `📖️process` import); resolved by itself.
- build4: `BUILD_OWNER_REGISTRY_INCONSISTENT` for a new artifact crate without a registry row; repaired with the named command `repo ./📜️script.ts verify build-owners sync` (added 12 rows, additions only).
- build5: `Bounded own inference members required` in `👁️observation/📥️reuse/🟨️.mjs` (an array or object of the compact graph exceeds `maximumMembers` 65536; the message named no path). The error now names the member count, the limit and the path (build6 shows where).
- build6: got past admission, the graph read and the member bound (no `Bounded own inference members` was reported) into the execution phase (cargo build, about 3900 s); the coordinator cancelled it because its broker livelocked on a warden-tight guard in the admission code (not a fault of the stdio component).
- build7: failed on `BUILD_SOURCE_AUTHORITY` (owner registry changed before source consumption); the owner-registry agent fixes that and runs build 8.

## Status
Fixed and tested: the measured stdio budget row, the typed bilingual `host-graph-scope-budget` refusal (never retried), and the member-bound error that now names count, limit and path. "Successfully ran target component" for `semio-hub-stdio-component` is not yet confirmed; it is carried by build 8.
