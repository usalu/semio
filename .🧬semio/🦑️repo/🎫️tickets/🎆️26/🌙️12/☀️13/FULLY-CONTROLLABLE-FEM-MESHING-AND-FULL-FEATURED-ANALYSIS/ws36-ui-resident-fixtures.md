# ws36 UI resident fixtures

## Cause
`size_of::<UiNodeRecord>()` grew 7176 -> 7696 (+520). `Component` (and `InputProps`, the largest variant) grew 3784 -> 4304.
Source: `InputProps.presentation: Option<UiText>` (idle-field display text, accessibility work); `UiText` is a fixed inline 516-byte buffer (`Option<UiText>` = 516), so one new field costs +520 with alignment.
`UiPatchOp::Upsert(UiNodeRecord)` is the largest op, so `size_of::<UiPatchOp>()` = 7696 too.
Other new fields (Tree/Table `interaction_domain`/`granularity`, `cell_ids`, `pressed`, `heading_level`) are not in the largest variant and do not move the maximum.

## Decision
Intended, kept. Shrinking would mean boxing the text, against the inline fixed-text design. Fixtures re-derived by hand.

## Derivation
- documentBytes = 128 * 7696 = 985088; aggregate = 64 * 985088 = 63045632.
- fullDocumentBytes = documentBytes + 17314 (measured; was +16274) = 1002402. 62 roots admitted: 62*1002402 = 62148924 <= 63045632-90040; 63 roots = 63151326 refused (2 slots free).
- peakResidentBytes = 490 nodes * 7696 + 6 * 17314 = 3874924; doubled = 7749848.
- ceilingSizedRoots = floor(63045632 / 8388608) = 7 (remainder 4325376).
- residentCapacity cases, floor((aggregate - fixed)/8388608): 0->7, 4325376->7 (exact edge), 4325377->6, 8388608->6, aggregate->0. Old edge values 65536/65537 no longer sit on the boundary, so they moved.
- Patch fixture: operationBytes 7696, componentBytes/inputBytes 4304, firstBackingBytes = 27672 + 7696 = 35368, placementGrants [0,4096,7695,7696,32768], placedBytes [0,0,0,7696,7696]. `firstPayloadBytes` 7168 is unreferenced, left.
- Runtime ownership fixture `patchAllocation.operationBytes` was already stale (6592); set to 7696 (TS asserts only <= and sum > 32768 turn limit).

## Files (under C:\semio\🧰️framework\🔨️modules\🖱️ui)
contract: 🎟️resident fixtures (tests, 🗃️fixed, 🌳️root, 🔄️refresh), ♻️retirement/🩹️patch fixture, 🔄️refresh-conformance doc comment (six -> seven).
runtime: 📃️document, 📤️output, 📏️ownership fixtures.
reactor patches: 📃️document-surface.json.
Repo grep for other copies: none (only unrelated numeric hits).

## Tests (lane m7)
- ui contract conformance: 45 passed
- ui contract laws: 18 passed
- ui runtime: 17 passed
- reactor patches: 48 passed
- TS surface-ownership oracle (bun, reads the fixtures): 40 checks ok
