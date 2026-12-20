# Replica boot: top-level cross-module schema reads, round 8

## Fault class

A lagging replica holds new code next to an old schema JSON file. A module of the boot import closure that reads `schema.definitions.X...` while it loads throws there, so the replica crash-loops and can never receive the schema it lacks. `ReplicaCutPolicy` (g1-m05) was one instance; this round closes the class.

## 1. Census

Entries walked (static imports only, `staticImportClosureV1`, new, beside `missingStaticImportsV1` with the same specifier rule): the seal entries (supervisor, command, resilience, attest), the replica engine `🔁️replica/🟦️.ts`, the boot entry `🥾️entry/🟨️.mjs`, `🧷️sidecars/🟦️.ts`, the mesh gate `🕸️mesh/🟨️.mjs`, the healer `🚑️healer/🟨️.mjs` and every code sidecar script of the topology. About 90 TypeScript and JavaScript files in the module, plus the files outside it that they import.

The detector parses each file with the TypeScript parser (test-only use of the `typescript` package), binds every relative `import x from "*.json"` and flags any property or element access on such a binding that is evaluated at import time. Function and method bodies, parameter defaults, instance members and type positions are lazy and skipped; static class members are eager. A read is cross-module when the JSON file is neither below the folder that owns it (the parent of a `🧬️schema` or `📖️texts` folder) with the reader inside, nor below the reader's own folder.

Found before the fix (nine reads in seven modules):

| Reader | Read | Fix |
|---|---|---|
| `🏮️status/🟦️.ts` | fleet-status `NativeBacklogReadPolicy` (two fields) | `REPLICA_STATUS_POLICY_V1` + typed refusal |
| `🛬️materialise/🟦️.ts` | lost-layout `Policy` | imports `LOST_LAYOUT_POLICY_V1` from the owner, now a constant |
| `🗜️compaction/🟦️.ts` | journal `SegmentPolicy.maximumEvents` | imports `SEGMENT_POLICY_V1` from the journal, now a constant |
| `🩺️attest/🟦️.ts` | storagekit `Protocol` (warn ms), apply-stall `Policy` (report ms), git `StageObservation` | `ATTEST_NEIGHBOUR_POLICY_V1` |
| `🩺️attest/🚦️readiness/🟦️.ts` | ready `Policy`, ready process-tree `Policy` | `READINESS_POLICY_V1` |

Also bound, with no cross-module reader left (own-module read at import, same fault in principle): the lost-layout `Policy` and the journal `SegmentPolicy`, because their constants are now what other modules import. Own-module top-level reads elsewhere (for example `🧯️delete-breaker`, `⚓️durable`, `🛑️apply-guard`) are out of the cross-module scope and unchanged: schema and code of one module are replaced together by the same snapshot.

## 2. Rebinding

- Policy constants travel with the code; each has a test that asserts equality with the schema.
- Live schema check: `replicaStatusRefusalV1(schema)` is pure and never throws. It answers the typed refusal `ReplicaStatusRefusal` (`code replica-status-schema-behind`, en and de, new definition in the fleet-status schema, added to the compact runtime subset and regenerated) when the schema lacks `ReplicaStatusRecord` or holds a differing `NativeBacklogReadPolicy`. The publisher, `writeReplicaStatusV1` and `requireReplicaStatusV1` take the schema as a port, publish nothing under a refusal and expose `refusal()`; the daemon names it once as a `blocked` event (`replica-status.json`), exactly like the cut. The boot is never blocked.
- Constants for values copied from neighbour modules do not need a live check: they only describe thresholds, and a divergence is caught by the equality tests.

## 3. Law test

`🔁️replica/🧪️tests/🔒️boot-schema-reads.test.ts`: walks the closure and fails on any eager cross-module JSON read, naming reader, access and file. Two further tests pin the detector (flags eager, nested, destructured, element, `Object.freeze(...)`, static member, `.mjs`; ignores arrow, function, parameter default, instance field, type, own and texts) and the walk through a re-export in a scratch tree, with tests directories excluded.

## Tests run (each by explicit path, pinned bun)

- `🔒️boot-schema-reads.test.ts`: 3 pass
- `🏮️status/🧪️tests/🟦️.ts`: 5 pass (2 new: bound policy and refusal equal the schema, four behind shapes refuse and write nothing; child process import)
- `🩺️attest/🧪️tests/🔒️bound-policies.test.ts`: 2 pass (new); `🩺️attest/🧪️tests/🟦️.ts`: 194 pass
- `🗃️lost-layout/🧪️tests/🟦️.ts`: 3 pass (1 new); `📒️journal/🧪️tests/🟦️.ts`: 159 pass (1 new)
- `✂️live-cut/🧪️tests/🟦️.ts`: 6 pass; `🛡️resilience/🧪️tests/🟦️.ts`: 33 pass
- fleet-status `🧪️tests/🗜️runtime/🟦️.ts`: 6 pass
- `🗜️compaction/🧪️tests/🟦️.ts`: 19 pass

## Not covered

Rust twins (`🌊️backlog/🦀️.rs` and the fleet-status status reader) bind `NativeBacklogReadPolicy` at compile time, so they are untouched. The law test covers static imports only; a dynamically imported module is lazy by definition.

## Blockers

None.

## Files changed

Below `🧰️framework/🛍️products/🦑️repo/🔨️modules/`:

- `📚️library/🏗️build/🚢️fleet-status/🧬️schema/🔣️.json`, `.../🧬️schema/🗜️runtime/🟦️.ts`, `.../🗜️runtime/🔣️.json`
- `🤝️shared-worktree/🛡️resilience/🧱️attestation-support/🟦️.ts` (`staticImportClosureV1`)
- `🤝️shared-worktree/🔁️replica/🟦️.ts`, `🏮️status/🟦️.ts`, `🏮️status/🧪️tests/🟦️.ts`
- `🤝️shared-worktree/🔁️replica/🗃️lost-layout/🟦️.ts`, `.../🧪️tests/🟦️.ts`; `🛬️materialise/🟦️.ts`
- `🤝️shared-worktree/📒️journal/🟦️.ts`, `.../🧪️tests/🟦️.ts`; `🗜️compaction/🟦️.ts`
- `🤝️shared-worktree/🩺️attest/🟦️.ts`, `🚦️readiness/🟦️.ts`, `🧪️tests/🔒️bound-policies.test.ts`
- `🤝️shared-worktree/🔁️replica/🧪️tests/🔒️boot-schema-reads.test.ts`
