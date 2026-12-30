# Neutral mutation roster gap

The production aggregate currently declares `configure-air-system` immediately after `remove-air-loop-terminal-zone`, followed near its end by `set-portable-weather` and `replace-surface-with-apertures`. The schema fixture KINDS/DIRECTORIES and the independent feature KINDS omit all three. The corresponding `mutationCatalogs[0].kinds` in the oracle manifest also omits them.

The discrepancy cannot be repaired safely by adding names alone. `structural-correspondence` additionally requires each direct owner source to contain `protocol::MutationKind`, and requires separate `🔺️diff/🦀️.rs` and `↩️inverse/🦀️.rs` files. Weather and air implement their cold semantics directly and do not have those two leaves; compound puts its `MutationKind` in mounted native/reference submodules and likewise lacks those leaves. The structural law must be redesigned around actual direct owned semantics, or the three implementations must be refactored into genuine domain leaves; empty compatibility files would falsify the law.

The independent `🏛️mutate-energy-model-1` suite requires at least one applied and one rejected committed quintet (before, mutation, after, diff, outcome) for each kind, scenario registration in its Rust vector tables and feature examples, plus independently implemented Python forward and inverse functions and vector roots. `🧱️mutation-vocabulary/🐍️.py` and the top-level oracle currently have none of the three. Adding their names to the feature KINDS without those cases fails its debug assertion. Oracle-manifest mutation entries and scenario IDs must match the new cases.

ConfigureAirSystem uses `{mutation: configureAirSystem, airLoopId, design, index}`; design fields are snake_case. Its populated reference data is `🧬️schema/📸️snapshot/🧳️state/🧪️tests/🌬️air-design.json`. Portable weather uses its separate pinned `weatherLink` and `portableWeather` authorities. Compound geometry uses ordered host/aperture arrays and validates both old and new groups; inverse aperture order is original snapshot rank.

No new roster or committed vector was claimed green in this pass. The independent compound Ajv/Three.js laws passed, but they do not supply the authoritative Rust diff/outcome bytes or test the other two operations. The native compiler and retained laws are still pending. Updating all three neutral suites is a release-critical outstanding task, not a reason to publish the current build.
# 06:21 UTC integration

The central-air owner now has real cold diff and inverse leaves. Its paired committed vectors cover creating a complete design and refusing an absent target loop. The Python second implementation checks both snapshots, outcomes, the expected diff and exact reverse replay in `20261228T062045944Z-74261-0dkh34`.

The portable-weather owner and both vectors are ready. Its independent replay passed in `20261228T061837023Z-68103-2elhpg`. The geometry owner and its committed cases are being integrated in parallel. Shared registration must enumerate complete pairs in the same patch so the aggregate, oracle, feature tables and fixture readers agree.


## Compound-specific completion

The compound owner now has genuine reference diff and inverse leaves, with direct `MutationKind` at the owner; the structural source checks for this kind have corresponding implementations. Two committed quintets are present under `🧪️tests/🧫️fixtures/🧬️mutations/🧱️surface/🪟️compound-vertices/✅️moves` and `⛔️missing`, with owner-local Rust law cases. The applied vector moves one host and two authored apertures supplied in reverse ID order; the diff is normalized by ID and the inverse is in original row order. The rejection addresses a missing host.

The independent neutral group is `🧪️tests/🏛️mutate-energy-model-1/🪟️compound/🐍️.py`, exporting VECTOR_ROOTS, VOCABULARY and EXTRA_INVERT, with `🦀️.rs` exporting COMPOUND_VECTORS. All ten include paths resolve. The independent Python check passed both forward/inverse+diff vectors (run 20261228T062308688Z-80730-jogst7); Ajv accepted both committed mutation documents (run 20261228T062139721Z-76904-alben3). These results do not execute the Rust subject.

Shared roster, feature scenario rows, global Rust/Python registrations and oracle manifest are intentionally owned by the coordinator. Weather and air neutral fixture work is separate. All native compile, exact retained receipts, cancellation and browser execution remain release gates.

## Compound-specific files

- [🦀️.rs](/Users/ueli/Documents/semio/✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧱️surface/🪟️compound-vertices/🦀️.rs)
- [🔣️.json](/Users/ueli/Documents/semio/✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧱️surface/🪟️compound-vertices/🔣️.json)
- [🔣️.json](/Users/ueli/Documents/semio/✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧱️surface/🪟️compound-vertices/🧬️schema/🔣️.json)
- [🦀️.rs](/Users/ueli/Documents/semio/✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧱️surface/🪟️compound-vertices/🧊️reference/🦀️.rs)
- [🦀️.rs](/Users/ueli/Documents/semio/✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧱️surface/🪟️compound-vertices/🧊️reference/🧪️tests/🦀️.rs)
- [🦀️.rs](/Users/ueli/Documents/semio/✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧱️surface/🪟️compound-vertices/🔺️diff/🦀️.rs)
- [🦀️.rs](/Users/ueli/Documents/semio/✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧱️surface/🪟️compound-vertices/↩️inverse/🦀️.rs)
- [🦀️.rs](/Users/ueli/Documents/semio/✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧱️surface/🪟️compound-vertices/🧳️native/🦀️.rs)
- [🦀️.rs](/Users/ueli/Documents/semio/✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧱️surface/🪟️compound-vertices/🧳️native/🏠️host/🦀️.rs)
- [🦀️.rs](/Users/ueli/Documents/semio/✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧱️surface/🪟️compound-vertices/🧳️native/↩️inverse/🦀️.rs)
- [🦀️.rs](/Users/ueli/Documents/semio/✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧱️surface/🪟️compound-vertices/🧳️native/🧪️tests/🦀️.rs)
- [🦀️.rs](/Users/ueli/Documents/semio/✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧱️surface/🪟️compound-vertices/🧪️tests/🦀️.rs)
- [🦀️.rs](/Users/ueli/Documents/semio/✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧱️surface/🪟️compound-vertices/🧪️tests/✅️moves/🦀️.rs)
- [🦀️.rs](/Users/ueli/Documents/semio/✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧱️surface/🪟️compound-vertices/🧪️tests/⛔️missing/🦀️.rs)
- [🐍️.py](/Users/ueli/Documents/semio/✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🏛️mutate-energy-model-1/🪟️compound/🐍️.py)
- [🦀️.rs](/Users/ueli/Documents/semio/✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🏛️mutate-energy-model-1/🪟️compound/🦀️.rs)
- [🔣️.json](/Users/ueli/Documents/semio/✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🧱️surface/🪟️compound-vertices/⛔️missing/🎯️outcome/🔣️.json)
- [🔣️.json](/Users/ueli/Documents/semio/✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🧱️surface/🪟️compound-vertices/⛔️missing/📸️snapshot/➡️after/🔣️.json)
- [🔣️.json](/Users/ueli/Documents/semio/✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🧱️surface/🪟️compound-vertices/⛔️missing/📸️snapshot/⬅️before/🔣️.json)
- [🔣️.json](/Users/ueli/Documents/semio/✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🧱️surface/🪟️compound-vertices/⛔️missing/🔺️diff/🔣️.json)
- [🔣️.json](/Users/ueli/Documents/semio/✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🧱️surface/🪟️compound-vertices/⛔️missing/🦠️mutation/🔣️.json)
- [🔣️.json](/Users/ueli/Documents/semio/✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🧱️surface/🪟️compound-vertices/✅️moves/🎯️outcome/🔣️.json)
- [🔣️.json](/Users/ueli/Documents/semio/✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🧱️surface/🪟️compound-vertices/✅️moves/📸️snapshot/➡️after/🔣️.json)
- [🔣️.json](/Users/ueli/Documents/semio/✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🧱️surface/🪟️compound-vertices/✅️moves/📸️snapshot/⬅️before/🔣️.json)
- [🔣️.json](/Users/ueli/Documents/semio/✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🧱️surface/🪟️compound-vertices/✅️moves/🔺️diff/🔣️.json)
- [🔣️.json](/Users/ueli/Documents/semio/✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🧱️surface/🪟️compound-vertices/✅️moves/🦠️mutation/🔣️.json)

## Compound shared registration rows

- Semantic roster: `replace-surface-with-apertures`; owner directory `🧱️surface/🪟️compound-vertices`; aggregate variant `ReplaceSurfaceWithApertures`; declaration order immediately after `set-portable-weather`.
- Feature examples: `replace-surface-with-apertures-moves-host-and-windows | 🧱️surface/🪟️compound-vertices | ✅️moves` and `replace-surface-with-apertures-refuses-missing-host | 🧱️surface/🪟️compound-vertices | ⛔️missing`, in both mutate and inverse tables.
- Rust neutral table: module `🪟️compound/🦀️.rs`, constant `COMPOUND_VECTORS`; its ten include paths resolve.
- Python neutral group: `_load` folder `🪟️compound`, exporting `VECTOR_ROOTS`, `VOCABULARY`, and `EXTRA_INVERT`.
- Oracle manifest: kind `replace-surface-with-apertures`, production variant `ReplaceSurfaceWithApertures`, and the two exact scenario IDs above.
