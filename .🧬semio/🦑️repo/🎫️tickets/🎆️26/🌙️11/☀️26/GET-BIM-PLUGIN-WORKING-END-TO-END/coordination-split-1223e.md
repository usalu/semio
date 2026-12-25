# Coordination split in ~/.frz/bim-1223e (2026-12-23)

The `commands-core` part of `batch0-1223.md`, ported from this tree's own sources. Not compiled; no lock files; no git changes.

The 12 command mounts (`create-entity`, `create-view`, `rename-entity`, `set-field`, `set-view`, `set-tool-option`, `edit-family`, `edit-schedule`, `set-camera`, `arm-utility`, `flip-walls`, `attach-walls`) moved from the coordination mirror to `semio-s-artifact-bim-model-commands-core`. Users now import `semio_s_artifact_bim_model_commands_core`; no re-export. The new manifest has the same dependency set as coordination (not pruned).

## Sizes (`split-tests-1223-measure.ts`, default features, wasm32; limit 4,000 lines)

| Crate | lib bytes / files / lines | test bytes / files / lines |
| --- | --- | --- |
| coordination before | 237,401 / 27 / 4,132 | 267,834 / 32 / 4,617 |
| coordination after | 168,778 / 15 / 3,061 | 198,650 / 19 / 3,530 |
| commands-core (new) | 68,775 / 13 / 1,086 | 69,336 / 14 / 1,102 |

1,071 active lines left coordination. Static check: no normal-dependency cycle through `commands-core`; its path dependency lines resolve to the new package.

## Open
- Compile and test; `Cargo.lock` needs the new package.

## New
- /Users/ueli/.frz/bim-1223e/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧱️core/📦️packages/🦀️rust/🦀️.rs
- /Users/ueli/.frz/bim-1223e/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧱️core/📦️packages/🦀️rust/Cargo.toml

## Changed
- /Users/ueli/.frz/bim-1223e/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🤝️coordination/📦️packages/🦀️rust/🪞️mirror/🦀️.rs
- /Users/ueli/.frz/bim-1223e/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🪑️families/🧪️tests/🔬️unit/📦️packages/🦀️rust/Cargo.toml
- /Users/ueli/.frz/bim-1223e/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️gestures/🧪️tests/🔬️unit/📦️packages/🦀️rust/Cargo.toml
- /Users/ueli/.frz/bim-1223e/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️gestures/📦️packages/🦀️rust/Cargo.toml
- /Users/ueli/.frz/bim-1223e/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📦️packages/🦀️rust/Cargo.toml
- /Users/ueli/.frz/bim-1223e/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml
- /Users/ueli/.frz/bim-1223e/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/📦️packages/🦀️rust/Cargo.toml
- /Users/ueli/.frz/bim-1223e/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/📦️packages/🦀️rust/Cargo.toml
- /Users/ueli/.frz/bim-1223e/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🧰️checks/🦀️.rs
- /Users/ueli/.frz/bim-1223e/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs
- /Users/ueli/.frz/bim-1223e/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📋️manifest/🦀️.rs
- /Users/ueli/.frz/bim-1223e/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️properties/🦀️.rs
- /Users/ueli/.frz/bim-1223e/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️properties/🧪️tests/🔬️unit/🦀️.rs
- /Users/ueli/.frz/bim-1223e/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/⌨️completeness/🦀️.rs
- /Users/ueli/.frz/bim-1223e/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/⌨️completeness/📤️first-export/🦀️.rs
- /Users/ueli/.frz/bim-1223e/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🎯️demand/🦀️.rs
- /Users/ueli/.frz/bim-1223e/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs
- /Users/ueli/.frz/bim-1223e/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️gestures/🧪️tests/🧷️app/🦀️.rs
- /Users/ueli/.frz/bim-1223e/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🩹️set-field/🧪️tests/🔬️unit/🦀️.rs
- /Users/ueli/.frz/bim-1223e/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🏷️rename-entity/🧪️tests/🔬️unit/🦀️.rs
- /Users/ueli/.frz/bim-1223e/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔃️flip-walls/🧪️tests/🔬️unit/🦀️.rs
- /Users/ueli/.frz/bim-1223e/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🪟️set-view/🧪️tests/🔬️unit/🦀️.rs
- /Users/ueli/.frz/bim-1223e/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔗️attach-walls/🧪️tests/🔬️unit/🦀️.rs
- /Users/ueli/.frz/bim-1223e/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎥️set-camera/🧪️tests/🔬️unit/🦀️.rs
- /Users/ueli/.frz/bim-1223e/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🏗️create-entity/🧪️tests/🔬️unit/🦀️.rs
- /Users/ueli/.frz/bim-1223e/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📋️edit-schedule/🧪️tests/🔬️unit/🦀️.rs
- /Users/ueli/.frz/bim-1223e/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧾️set-property/🦀️.rs
- /Users/ueli/.frz/bim-1223e/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔭️create-view/🧪️tests/🔬️unit/🦀️.rs
- /Users/ueli/.frz/bim-1223e/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✂️split-wall/🦀️.rs
- /Users/ueli/.frz/bim-1223e/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧬️edit-family/🧪️tests/🔬️unit/🦀️.rs
- /Users/ueli/.frz/bim-1223e/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🛠️arm-utility/🧪️tests/🔬️unit/🦀️.rs
- /Users/ueli/.frz/bim-1223e/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/📦️packages/🦀️rust/📜️script.ts
- /Users/ueli/.frz/bim-1223e/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.toml

## Static review (2026-12-23, not compiled)
No errors found; no source edits. Checked by a module-tree walk over every BIM crate: coordination and commands-core mounts resolve; users of `commands_core`/`coordination` declare the dependency; no leftover old-path or unimported command references; command files have no `crate::`/`pub(crate)`/foreign impls; all 7 dependents forward `commands-core/testkit` and their paths resolve; every file naming `commands_core` is mounted; no normal-dependency cycle among BIM crates; workspace member and `📜️script.ts` package entry present.
Not covered: type/trait resolution and unused-item lints (needs cargo); cycles through crates outside the BIM plugin.
