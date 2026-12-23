# 📃️ Flow List extension

Status: code and tests written, not compiled or run. My own queued runs were stopped on request (build-queue-rule.md); the main session runs the combined Rust build and test runs and sends back errors and results. Timings for 1,000 and 100,000 items are therefore still missing.

## Operators (46)

| Group | Operators (`list.` prefix) |
|---|---|
| Create | `empty`, `pack`, `range`, `series`, `repeat`, `create` (variadic `items`), `cross` |
| Take | `get`, `size`, `first`, `last`, `slice`, `take`, `drop`, `everyNth`, `split`, `chunk`, `window` |
| Change | `set`, `append`, `insert`, `remove`, `concatenate` (variadic `lists`), `flatten`, `reverse`, `rotate`, `shuffle`, `replaceAll`, `transpose`, `interleave` (variadic `lists`), `weave` |
| Select | `cull`, `partition`, `dispatch`, `unique`, `union`, `intersection`, `difference`, `indexOf`, `contains`, `countOf` |
| Order | `sort`, `sortBy`, `groupBy`, `zip`, `unzip` |

Map, filter and reduce with a function are core nodes and are not part of this extension.

### Behaviour worth knowing
- `empty`, `pack`, `get`, `size`, `set`, `append`, `first`, `last` evaluate in one short call. The other 38 are a retained job: one step computes from the borrowed input, further steps write 1024 entries each, with progress and cancellation.
- Existing ids and channel names are unchanged. `set`, `remove` and `get` now refuse an index out of range, and `range` refuses a negative count; before, they ignored it or added a gap.
- `slice` includes both ends; negative indices count from the end. `take`, `drop` and `split` accept negative counts the same way.
- `flatten`, `concatenate`, `interleave` and every other operator that could mix value kinds refuse a mixed list on the node. `zip` and `transpose` rows may mix kinds.
- `partition` needs one boolean per item; `cull` and `dispatch` repeat their mask or pattern.
- `cross` gives two aligned lists (`left`, `right`), not a list of pairs.
- `groupBy` gives a dictionary of lists (`groups`) and the keys in order of first appearance (`names`).
- `shuffle` is Fisher–Yates driven by SplitMix64 from the seed.
- `range`, `series`, `repeat` and `cross` create at most 65,536 items (the core's limit per node); all windows of `window` together hold at most 1,000,000.

## Audit findings
- `set`, `remove` and `get` refuse an index out of range, including negative ones without `wrap`; `range` is capped. Each has cases.
- `get` reads `count` on purpose and declares no channel for it: the host injects the number of output ports under that name.

## Tests
Shared cases: `🧪️tests/🧫️fixtures/🔣️.json` (177 cases). Rust: `🧪️tests/🔬️unit`. Oracle (lodash and BigInt): `🧪️tests/🔮️oracle/🟦️.ts`.

`empty` and `pack` have no refusal case: they accept everything.

## Files
In `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📃️list`: `🦀️.rs` (rewritten), `⏱️job/🦀️.rs`, `⚡️immediate/🦀️.rs`, `🧺️bulk/🦀️.rs`, `🌐️translations/🔣️.json`, `🧪️tests/🔬️unit/🦀️.rs`, `🧪️tests/🧫️fixtures/🔣️.json`, `🧪️tests/🔮️oracle/🟦️.ts`. In this ticket: `extensions/list-translations.py` (writes the translations).

## Open
- Generic channels (`value`, `replacement`, `item`) declare no value types, so any wire fits.
- `🧩️component/🔣️.json` still embeds the old manifest; packaging has to regenerate it.

## Extension registry switch (22 Dec)

`extension_manifest_json()` now uses `extension_manifest(FlowExtensionDefinition { .. })` with `🌐️translations/🔣️.json`; the guest bundle contributes one app-neutral `flow.extension` topic. The standalone guest test, the unit test and the package description follow. `🧩️component/🔣️.json` and `🛂️.descriptor.semio` still hold the old manifest until a build regenerates them.

## Order of schema names (22 Dec)

`list mixes schema a and b` names the list's schema first, then the added value's (`set`, `append`, `insert`, `replaceAll`). TypeScript oracle: 178 of 178 pass (`sh ts-tests.sh list ..`). Rust not built.
