# Schema Drift Audit of Displaced `🔣️.json` Copies (2026-12-14)

Scan: `schema-drift-scan.py` compared every lost copy `.cache/f/lost/*/<path>/🔣️.json` (108 files under `🧰️framework`, `✏️s`, `🌎️hub`, all parse, all have a live counterpart) with its live file for `properties` keys, `enum` values, `required` entries, `definitions`/`$defs` entries and loosened numeric bounds. 16 live files have candidates. Helpers in this folder: `schema-drift-scan.py`, `schema-drift-summary.py`, `schema-drift-merge.py` (JSON-span based surgical insert), `schema-drift-apply.py`, `schema-drift-storage-gate-check.test.ts`. Scan output: `🗑️generated/schema-drift-scan.json`. Backups of the merged live files: `🗑️generated/schema-merge-backup/` (`dd995b0367af.json` storage-gate, `1fe5b52bfd9e.json` trusted-catalog; name = first 12 hex of sha256 of the repo path, to stay below 256 chars).

Evidence was gathered with ripgrep over `🧰️framework`, `✏️s`, `🌎️hub` (TS, Rust, Python, JSON, excluding `.cache`, tickets and the schema itself).

## Merged (2 files)

1. `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🧬️schema/🔣️.json`: added `definitions.FloorCase` and `definitions.ReuseCase` (from lost HLC 1796956512951). Evidence: the live `🧪️tests/🟦️.ts` (modified Dec 14 05:51) compiles `{...schema, $ref:"#/definitions/FloorCase"}` and `.../ReuseCase` against this schema, and the live fixture has `floorCases` and `reuseCases`. Without the definitions Ajv throws. Result: new check `schema-drift-storage-gate-check.test.ts` validates every floor and reuse case: 1 pass, 0 fail. `📐️scope.test.ts` 2 pass, `🌱️lane-grow.test.ts` 3 pass. `🧪️tests/🟦️.ts` still fails to load with `Export named 'graphStorageUnitsV1' not found` in `../🟦️.ts` (component-pass): this is a code export, not a schema item, present only in the older lost copy `lost/1796956320821-000008-g1-server/.../🧩️component-pass/🟦️.ts`; left open (see below).
2. `🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🔣️.json`: added `$defs.TrustedBundleGroupedPackageV1` and `$defs.TrustedBundleMixedV1` (from lost HLC 1796965389294). Evidence: live `🧩️group-package/🟦️.ts` runs `compileJsonSchemaSubset(catalogSchema.$defs.TrustedBundleGroupedPackageV1, ...)` at import, live `🧩️mixed-bundle/🔣️.json` refs `#/$defs/TrustedBundleMixedV1`, the mixed-bundle schema test and the Rust modules `group-package`, `mixed-bundle`, `plugin-module/grouped` use the types. All `$ref` targets of the two definitions exist in the live file. Result: `mixed-bundle/🧪️tests/🔒️schema.test.ts` 1 pass, `group-package/🧪️tests/📦️producer.test.ts` 1 pass, `mixed-bundle/🔏️generation/🧪️tests/🟦️.test.ts` 2 pass. `group-transport/🧪️tests/🟦️.test.ts` fails with `Trusted factory transport bytes changed: packages/example/editors/component.wasm` (fixture bytes; it does not use the merged definitions and the group-transport schema is untouched; not caused by this merge). Rust tests not run (no cargo allowed).

## Left out: intentionally removed or relocated

| Live schema (short) | Lost item | Decision and evidence |
|---|---|---|
| native-build/🎟️admission | `definitions.UnitCeilingVerdictV1`, `ObservationV1` | Moved: `🏔️ceiling/📋️verdict/🧬️schema/🔣️.json` now carries `UnitCeilingVerdictV1`; learned-peaks TS reads `ObservationV1` from its own `📒️learned-peaks/🧬️schema`. No code reads them from the admission schema. |
| build/📸️checkout-snapshot | `Receipt.selection` inline `entries`, `omitGeneratedOutputLinks` | False positive: live refactored to `$ref #/definitions/Selection`, which declares both (scanner flagged "LIVE-ELSEWHERE"). |
| checkout-snapshot/💽️volume | `Policy.attach`, `Policy.withoutOwners` (+ required) | Live TS never reads them (`attach` now built by `nativeImageAttachCommandV1`; `noowners` has no reference anywhere). Live policy file has no such keys and the schema is closed, so adding them as required would break. |
| build/🦀️test-rust | `Policy.texts.childRefused` | Zero references in live code. |
| build/🗄️cas | `Holder.pins` (session leases: `leaseMs`, `share`, `queues`) | No reader in holders TS or reclaim Rust; `CasHolderV1` type and `valid()` have no `pins`. |
| build/🏡️resident | `definitions.SliceWorker` | Renamed to `SliceWorkerStatus` in live schema and code. |
| build/🏛️sealed | `blockedExplicitRecheckMilliseconds` | Zero references. |
| caching/cargo/🗃️unit-cache | `Event.kind` "canonical", `EntryMissReason` "diverged", `LaneVolumeProbe` | No emitter or reader; live `EntryMissReasonV1` type has no `diverged`. |
| native-build/💾️storage | `Allocation.namespace`, event `namespace-created`, `NamespaceIdentity/Receipt/Protocol/Case`, `ImageConsumerProtocol` | Live test `💾️cache/🧹️retirement/🧪️tests/🟦️.ts` asserts `namespace-created` is rejected (`toThrow`) and absent from text. Other defs have no references. The other flagged oneOf entries (`committed`, `retiring`, `retired`, `id`, `state`, `expectedSequence`, `allocation`) are positional false positives: live oneOf was reindexed and still has them. |
| shared-worktree/🔁️replica | `EventName` "stale-base", "held"; `Status.held` | Zero event emitters, no `event.stale-base` text; the deletion guard lives in `🧯️delete-breaker`. Live `Status.bootstrap.held` exists. |
| build/🔬️test-file | `Policy.remoteGrace` (+ required) | See open item 1. Left out: lost HLC order shows the Dec 13 copy (m03) dropped it in favour of `pool`, the live policy JSON and runner no longer carry it. |
| test-file | `pool.graceMs` minimum 0 (live 1) | Loosened bound not needed: live policy uses 30000, no fixture or test passes 0. |
| commands/🗂️registry | `Scopes.items.maxLength` 256 (live 190, no `pattern`) | Longest scope in any registry fixture is 5 characters; 190 is the stricter live bound. |
| caching/💾️storage/🔒️enforcement/📦️budget | `elasticPartition.maximumBytes` maximum 137438953472 (live 34359738368) | Live policy (all three partitions) and every fixture use 32 GiB, equal to the live maximum. |
| commands/🛠️dev/🌱️birth | `PlaygroundRequest.allOf[6]` variant enum adds "sourcing" next to "cad" | Live `rootDevPlaygroundPreparedChildV1` only accepts `variant === "cad"`; live fixture `sourcing-retained.json` case `emitter` is `accepted:false`. |

## Open items (not schema merges)

1. test-file `remoteGrace`: live `🌐️remote/⏳️grace/🟦️.ts` and `🧪️tests/⏱️remote-race` still reference `policy.remoteGrace`, but live `🔣️.json` (policy), schema and `🏃️run/🟦️.ts` dropped it (lost run copies of Dec 11 and Dec 12 contain the race). Running `🧪️tests/⏱️remote-race/🟦️.ts`: 2 pass, 7 fail (`signal` undefined in the runner hook), so the test and the grace module are orphaned against the live runner. If the race is wanted, restore `remoteGrace` in the policy JSON (value in lost `1797049991959-000000-g1-server`: unknownExpectedMs 10000, baseMs 5000, factorBasisPoints 20000, floorMs 10000, ceilingMs 60000), the schema property and the runner together; otherwise delete the two orphans. Not done here: it is a feature decision beyond schema restore.
2. `graphStorageUnitsV1` missing from live `component-pass/🟦️.ts` (needed by `storage-gate/🧪️tests/🟦️.ts`), present in older lost copy `lost/1796956320821-000008-g1-server`.
3. `trusted-catalog/group-transport` test fails on fixture bytes (unrelated to the merge).

## Summary

16 candidate schemas, 2 merged (4 definitions), 14 left out with evidence; the earlier `maximumPersistentBytes` and `Partition "state"` cases no longer show up (already live).
