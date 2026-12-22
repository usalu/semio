# Funded child retirement and the image custody record

## Failure
`Unknown entry exceeds exact Native creator inventory` while retiring `p-16c1dec9` for rebirth. The child directory holds `custody.json`, `fixed.dmg`, `image.json`, `m`, `substrate-birth.json`. The staged receipt was returned (`image.json` pins it), so `substrate-birth.json` was accepted; `custody.json` was the single unknown entry (5 entries against a cap of 4).

## Declaration (schema first)
`🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🧬️schema/🔣️.json` now declares `ImageCustodyRecordProtocol` (filename, maximum bytes) and the closed `ImageCustodyRecord` document, next to `FundedStageReceiptProtocol`. The native-build layer stays product-neutral; the compiler product constant is tested against the declaration.

## Behaviour
- New `🏷️custody-record/🟦️.ts`: optional record, bounded read, closed schema, no symlink or hard link, identity stamp rechecked before removal.
- Removal order (declared in `🪦️funded-retirement/🟦️.ts`, from the schema filenames): `fixed.dmg`, `image.json`, `substrate-birth.json`, `custody.json`, `m`, directory. The custody record is the last file to go, so a half retired image still reads as custodied until its mount is gone.
- Crash replay: the roster captures custody identity; classification accepts only a deletion prefix, replay validates the record content each step; a record that appears later or vanishes early refuses; any other name (also `custody.json.bak`) refuses.
- The intent schema admits the name and six rows.

## Rest of the rebirth path (read end to end)
retire (`⚙️ports.ts` -> `retireRepositoryCacheStoreFundedChildStorageV1` -> funded retirement) was the only roster-aware step on the child directory. `makeRoomForDarwinCompilerChildV1` takes the same path, so it was failing the same way. Birth: `fundDarwinCompilerChildV1` creates a new directory (new geometry, new key), the leftover judge counts entries only. Born: `repositoryCommittedDarwinCompilerLaneV1` needs `image.json`, `fixed.dmg`, `substrate-birth.json` only. Adopt: `provisionDarwinCompilerSubstrateV1` -> `verifyCommitted` -> `reregisterDarwinCompilerLaneCustodyV1` writes `custody.json` into parent and new child. Unaffected: the disposable child cleanup (`names(...,3)` in the command, fresh births have no record yet) and the leaked-birth reaper, which only treats a populated directory with the record as foreign and therefore keeps it.

## Tests and oracles
Corpora: `🔣️roster.json` (order, rows, 22 cases), `🔣️paths.json`, `🔣️replay*.json`, `funded-retirement.json`, `🏷️custody-record/🧪️tests/🔣️.json`. Oracles: SQLite in the TS tests and `🪦️funded-retirement/roster-oracle.py` (`python3 -I`, 22 cases agree). Pre-existing failures unrelated to this change are listed in the chat report.
