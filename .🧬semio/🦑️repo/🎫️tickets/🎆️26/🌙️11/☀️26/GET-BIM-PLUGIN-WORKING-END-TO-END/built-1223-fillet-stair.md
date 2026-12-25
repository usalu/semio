# 🪃️ Fillet tool and stair turns (agent bim-features)

Nothing was compiled or run in Rust. Both language-neutral fixtures pass their independent Python checks (`python3 -I fillet-oracle-1223.py <fixture>`: `plain failed 0`; `stair-turn-oracle-1223.py`: `failed 0`). Shapely is not installed here, so the checks ran on plain vector algebra (the fillet script uses Shapely when present).

Paths below are under `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/`.

## Fillet (utility `fillet`, Alt+F, "Fillet two walls or beams" / "Zwei Wände oder Träger ausrunden")

- New: `🧵️gestures/🪃️fillet/{🦀️.rs, 🧫️fixtures/🔣️.json, 🧪️tests/🔬️unit/🦀️.rs}`.
- Press two walls or two beams on the sides that stay. Radius: typed number, else option `fillet.radius`, else 0.5 m. Live ghost of both members and the arc.
- One history row: `set-wall-axis`/`set-beam-axis`, `move-opening` so openings keep their place, `set-beam` for inclined beams, `create-wall`/`create-beam` with a bulged axis and the first member's type.
- Refusals: parallel, curved member, radius too large (names the largest), wall with beam, opening no longer fits.
- Wiring: `🧵️gestures/🦀️.rs`, `🪛️utilities/🦀️.rs`, `🦀️.rs`, `🔀️args-bridge/🦀️.rs`, `🎮️commands/🛠️arm-utility/🦀️.rs`, `📢️fault-notices/🦀️.rs`, two terminology files, `🎮️commands/🪜️move-storey/📦️packages/🦀️rust/{Cargo.toml, 🪞️mirror}` (new deps mut-any-160, -170, -173), the gesture unit-test mirror, completeness, unit and refresh-scope tests.

## Stair turns

- `🧵️gestures/📍️point/🦀️.rs`: options `stair.shape|turn|split|gap|landing`; next/previous keys step straight, L, U; mirror key swaps the L side; preview shows flights, risers and landings.
- New: `📍️point/🧫️fixtures/🔣️.json` and a test in `📍️point/🧪️tests/🔬️unit/🦀️.rs`.
- Properties of existing stairs (`🧩️entities/🧮️field-tables/🦀️.rs`): flight shape, turn side, riser share, well. Rows that do not apply are hidden; the text field `flight` stays.
- `🎮️commands/🧰️set-tool-option`: stores the fillet and stair options, fixture cases added.

## Open

1. **No options rail for `fillet.radius` and `stair.*`.** `🎛️chrome/🦀️.rs` was held by be94ebc4-e9b6-4f58-b8fd-1157a98e5f37 (asked three times). Needed: in `tool_option_measures`, before `group_of(utility)?`, a branch for `fillet` (number `radius`) and `stair` (selects `shape`, `turn`; numbers `split`, `gap`, `landing`) calling `setToolOption` with `tool` = `fillet`/`stair`, plus labels. Until then: typed radius and the gesture keys work; split, gap and landing of new stairs can only be set through the command or edited afterwards.
2. Fillet handles straight members only. Curved members are refused; line/arc and arc/arc fillets are not built.
3. A U turn has no side: `StairFlight::UTurn` holds only `gap` and always turns left. A right U turn needs a schema change. `mirror-elements` refuses U stairs for the same reason.
4. Inference and solids handle L and U flights (runs, landings, treads, risers, stringers, plan linework, IFC stair type). Gaps seen by reading: nothing checks `landing_depth` against the width (in an L turn a shallower landing makes the flights overlap); selection handles only move the foot and direction.
5. Entities crate is at 259,973 of 262,144 bytes (24 files): 2 KB headroom.
6. `Cargo.lock` of the BIM workspace gains the three new dependency edges on the next build.
