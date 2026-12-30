# Decoded model cache

The missing `🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/📦️model-cache/🟦️.ts` now supplies the host-port cache. It retains least-recently-used entries under both count and safe-integer byte budgets. Reading an entry refreshes recency; replacement removes the old charge; oversized, non-finite, negative and fractional byte estimates are not admitted. Eviction removes cache references without disposing models that active consumers may still hold. The separate estimate owner must supply conservative decoded sizes.

The adjacent neutral `🧪️tests/cases.json` and schema exercise entry pressure, read recency, byte pressure, replacement and oversized admission. Ajv validates the fixture, and the tests compare results against the independent `lru-cache` implementation. Additional tests cover invalid estimates, invalid limits and active ownership.

Managed command: `repo tools exec --light bun -- test ./🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/📦️model-cache/🧪️tests/🟦️.test.ts`. Red run `20261230T055618906Z-47934-n3z0b1` found the missing module; final run `20261230T055652651Z-56026-pmu8kg` passed 5/5. This focused test does not establish integration until the separate estimate module is present and the renderer suite runs.

## Reconciliation after synchronized source update

The synchronized cache retained LRU semantics but accepted invalid limits and fractional byte charges. It also added charges before eviction, so a valid near-`MAX_SAFE_INTEGER` budget could round the intermediate sum and undercount future entries. Run `20261230T055940339Z-96569-p31vw4` reproduced all three issues. The live implementation now validates limits and charges as safe integers and evicts before adding; it retains the synchronized implementation’s structure and ownership behavior. Final focused run `20261230T055955197Z-515-owe4h3` passed 6/6, including a new precise-accounting regression.
