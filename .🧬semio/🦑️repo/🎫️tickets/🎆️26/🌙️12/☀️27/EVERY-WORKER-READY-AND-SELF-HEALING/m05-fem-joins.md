# m05 FEM: which text wins where live went on

Written 29 December 2026. Per path: `m05-fem-joins.json`. Read from the texts and the journals; nothing was compiled and no joined text was built. `…/` stands for `🏅️standards/🔖️1/🪆️subsets/🌐️any/`, paths are relative to `✏️s/🔌️plugins/🏗️fem/`.

## Groups

| Group | files with >5 lines | with up to 5 |
|---|---|---|
| ask: m21 export geometry | 1 | 2 |
| m05+: case.id fix | 0 | 1 |
| m05+: framework follow-up Canvas2dScene | 2 | 1 |
| m05+: framework follow-up DslReceiving | 2 | 0 |
| m05+: m21 file import/export | 15 | 11 |
| m05+: proto qualification | 1 | 0 |
| m05: later entry already in m05 | 0 | 1 |
| m05: m14 older or reduced state | 130 | 146 |
| m05: nothing but base or earlier text | 2 | 53 |

- Files of more machines than g1-m14 (43): g1-m21 added one feature, g1-m22 one framework field, g1-m18 one proto fix and one test mount; entries by g1-server are copies of others' texts.
- g1-m14 only: no own feature found. Its lines use older names (`memberUdl`, `animation`), a widget `"number"` that the framework no longer declares, or lack m05's later parts.

## Before the joined texts are built

- **m21 was built on the reduced model.** Its new exchange modules on live (`⚙️engine/🔀️exchange`, `…/🚪️io/🔀️exchange` of 2D) use `FemLoad::MemberUdl`; m05 renamed it `MemberLoad`. The `m05+` lines of m21 compile only after that engine is moved to m05's model.
- **Derives:** other records that m05 added may need `DslReceiving` too; only types present on both sides were compared.
- **Line ends:** 168 of the 368 m05 texts have CRLF (g1-m05 is Windows).
- **Counts in tests** (`ids.len()`, `entries.len()`) must be recomputed as m05's number plus m21's rows, not copied.

## `ask`

- `◻️2d/…/🚪️io/📤️export/🧩️geometry/🦀️.rs`: m21 rebuilt this export on its exchange engine and m05 changed the same code: two implementations.
- `🧊️3d/…/🚪️io/📤️export/🧵️serializers/🔺️stl/🔖️ascii/✳️any/🦀️.rs`: m21 rebuilt this export on its exchange engine and m05 changed the same code: two implementations.
- `🧊️3d/…/🚪️io/📤️export/🧵️serializers/🧊️obj/🔖️3.0/✳️any/🦀️.rs`: m21 rebuilt this export on its exchange engine and m05 changed the same code: two implementations.

## `m05+`

** case.id fix**

- `🧊️3d/…/✏️editor/🧵️session/📸️snapshot-preflight/🦀️.rs` (1 lines)

** framework follow-up Canvas2dScene**

- `◻️2d/…/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🦀️.rs` (1 lines)
- `◻️2d/…/✏️editor/🎭️modes/✏️edit/🪟️windows/🧱️model/🖼️structure-and-live-layers/🦀️.rs` (1 lines)
- `◻️2d/…/👁️viewer/🎭️modes/👁️view/🪟️windows/🧱️model/🦀️.rs` (1 lines)

** framework follow-up DslReceiving**

- `◻️2d/…/🧬️schema/🏗️structure/🦀️.rs` (6 lines)
- `🧊️3d/…/🧬️schema/🏗️structure/🦀️.rs` (3 lines)

** m21 file import/export**

- `🧊️3d/…/✏️editor/🗃️retained-commands/🦀️.rs` (16 lines)
- `🧊️3d/…/🚪️io/📦️packages/🦀️rust/🦀️.rs` (38 lines)
- `🧊️3d/Cargo.toml` (30 lines)
- `🧊️3d/…/🚪️io/🦀️.rs` (31 lines)
- `🧊️3d/…/✏️editor/📋️manifest/🦀️.rs` (29 lines)
- `◻️2d/…/🚪️io/🦀️.rs` (30 lines)
- `◻️2d/…/✏️editor/🚀️ui-helpers-and-app-assembly/🦀️.rs` (28 lines)
- `◻️2d/…/✏️editor/🎛️play-app-editor/🦀️.rs` (10 lines)
- `◻️2d/Cargo.toml` (26 lines)
- `◻️2d/…/🚪️io/📦️packages/🦀️rust/🦀️.rs` (29 lines)
- `🧊️3d/…/✏️editor/🖥️play-app/🦀️.rs` (10 lines)
- `◻️2d/…/✏️editor/🧾️retained-command-contracts-and-work/🦀️.rs` (15 lines)
- `🧊️3d/…/✏️editor/🧪️tests/🔬️unit/🦀️.rs` (10 lines)
- `🧊️3d/…/🧬️schema/🦀️.rs` (9 lines)
- `◻️2d/…/🧬️schema/🦀️.rs` (6 lines)
- `◻️2d/…/✏️editor/🦀️.rs` (5 lines)
- `◻️2d/…/✏️editor/🧪️tests/🔬️unit/🦀️.rs` (5 lines)
- `🧊️3d/…/✏️editor/🦀️.rs` (4 lines)
- `◻️2d/…/🚪️io/🧪️tests/🔬️unit/🦀️.rs` (3 lines)
- `🧊️3d/…/✏️editor/🎮️commands/📦️packages/🦀️rust/🦀️.rs` (2 lines)
- `◻️2d/…/✏️editor/🎮️commands/📦️packages/🦀️rust/🦀️.rs` (2 lines)
- `🧊️3d/…/🚪️io/🧪️tests/🔬️unit/🦀️.rs` (2 lines)
- `◻️2d/…/✏️editor/🧪️tests/🧫️fixtures/⚖️declared-verb-examples/🔣️.json` (1 lines)
- `🧊️3d/…/✏️editor/🧪️tests/🧫️fixtures/⚖️declared-verb-examples/🔣️.json` (1 lines)
- `🧊️3d/…/✏️editor/🎮️commands/📦️packages/🦀️rust/Cargo.toml` (1 lines)
- `◻️2d/…/✏️editor/🎮️commands/📦️packages/🦀️rust/Cargo.toml` (1 lines)

** proto qualification**

- `🧊️3d/…/🧬️schema/🛰️.proto` (4 lines)

