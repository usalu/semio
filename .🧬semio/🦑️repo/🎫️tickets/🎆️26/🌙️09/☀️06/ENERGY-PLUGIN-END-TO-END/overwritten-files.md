# Energy files another machine's version replaced on 2026-12-23

From `.cache/f/conflicts/events.jsonl` (reason: newer write wins). `now` compares the live file with the winning version and with HEAD.

| Local time | From | File | Now |
| --- | --- | --- | --- |
| 13:02 | g1-m17 | `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🦀️.rs` | changed since |
| 13:02 | g1-m17 | `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🦀️.rs` | changed since |
| 13:02 | g1-m17 | `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🧬️original/📜️carrier/🦀️.rs` | changed since |
| 13:04 | g1-m21 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🔋️energy/🦀️.rs` | still the winning version, equal to HEAD |
| 13:04 | g1-m21 | `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎛️retained-commands/🦀️.rs` | changed since |
| 13:04 | g1-m21 | `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/🔎️indexed/🦀️.rs` | changed since |
| 13:04 | g1-m21 | `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs` | changed since |
| 13:04 | g1-m21 | `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧮️reduce-and-helpers/🦀️.rs` | changed since |
| 13:11 | g1-m17 | `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs` | changed since |
| 13:26 | g1-m21 | `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🦀️.rs` | changed since |
| 13:26 | g1-m21 | `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📚️examples-and-manifest/🦀️.rs` | changed since |
| 13:26 | g1-m21 | `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🟦️.ts` | changed since |
| 14:08 | g1-server | `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml` | changed since |
| 14:54 | g1-m21 | `✏️s/🔌️plugins/🔋️energy/Cargo.lock` | changed since |
| 14:54 | g1-m21 | `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/Cargo.lock` | changed since |
| 14:54 | g1-m21 | `✏️s/🔌️plugins/🔋️energy/🧩️extensions/🌦️epw/Cargo.lock` | changed since |

## Lost versions

The daemon keeps every replaced version in `.cache/f/lost/<id>/`, with path and origin in `.lost.json`. `.cache/energy-goal/lost2.py` lists the energy ones and how many of their lines the live file lacks.

## Comparison with the lost versions (19:45–19:55, not compiled)

Compared against `.cache/energy-goal/lost`. `A` = energy `.../✳️any`.

| File | Still missing, now restored |
| --- | --- |
| `A/🚪️io/🦀️.rs` | `derived_analysis` (`EnergyModelAnalyzer`, referenced but defined nowhere); composer import of epJSON and gbXML (`DEP_EPJSON`, `DEP_XML`); canonical JSON as export source (`JSON_SOURCE_DIALECT`, `rebuild_native_snapshot`, the IDF, ZIP and epJSON rows); the two registry tests; a doubled `#region` line removed |
| `A/🧬️schema/📸️snapshot/🦀️.rs` | `stdio.xml` in `ENERGY_MODEL_IMPORT_STDIO_KINDS` (gbXML) |
| `A/🚪️io/📤️export/📣️report/🦀️.rs` | bounded `summary` (`SUMMARY_OBJECTS`); the rest of the live file kept |
| bim `.../📤️export/🔋️energy/🦀️.rs` | `Vec<Note>` signatures, `warning(Note)` and the header line; the live `Vec<String>` did not match `🏗️build` and the tests |

Nothing to restore: `🎛️retained-commands`, `📊️results/🔎️indexed` (`PayloadLedger` is in the live file, rewritten), `🧮️reduce-and-helpers` and `🎮️commands` (`export-epjson` is replaced by `export-model`; weather and ledger paths exist elsewhere), `✏️editor/🦀️.rs`, `✏️editor/🟦️.ts`, `🚪️io/📥️import`, `🚪️io/📤️export`, the `Cargo.toml` files, `Cargo.lock`. `A/🚪️io/📤️export/📣️report` and `✏️editor/🔀️file-transfer` were being edited by another worker at 19:45.
