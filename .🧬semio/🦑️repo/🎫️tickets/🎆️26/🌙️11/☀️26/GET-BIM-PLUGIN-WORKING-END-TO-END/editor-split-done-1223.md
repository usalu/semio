# ✂️ `-export-commands` carved out of `-bim` (2026-12-23)

Done in `~/.frz/features1223` after `editor-split-1223.md`. Script: `editor-split-1223-apply.py` (one run, not repeatable; one follow-up fix placed the new `host` field inside the `Self { … }` literals). **Nothing was compiled or run.** `split-tests-1223.patch` was not applied.

`A` = BIM `🪆️subsets/✳️any`, `E` = `A/✏️editor`, `C` = `E/🎮️commands`.

## Sizes (closure reader: bytes / files / lines; limits 262,144 / 32 / 4000)

| Crate, cfg | before | after | free after |
| --- | --- | --- | --- |
| `-bim` lib and `testkit` | 241,090 / 15 / 3560 | 155,514 / 8 / 1948 | 106 KB, 2052 lines |
| `-bim` `test,testkit` (cfg(test) fixture counted by the reader, not by the build) | 285,726 / 22 / 4263 | 200,150 / 15 / 2651 | 61 KB, 1349 lines |
| `-export-commands` | | 92,579 / 11 / 1751 | 169 KB, 2250 lines |

## Moved modules (mounts only, no source file moved)

`export_model` (with `gbxml`), `export_sheets`, `export_schedule_csv` (with `🧵️.rs`), `analyse_model`, `import_model`. `-bim` re-exports them at the same paths.

## New files

- `C/📤️export-model/📦️packages/🦀️rust/{Cargo.toml, 🦀️.rs, 🪞️mirror/🦀️.rs}`
- `C/📤️export-model/🎯️host/🦀️.rs`: `ExportCommands` and `ExportHost`
- `C/📤️export-model/📡️scope/🦀️.rs`: `checked`, `download`

## Changed files

- The five `Work` sources (`export-model`, `gbxml`, `export-sheets`, `export-schedule-csv/🧵️.rs`, `analyse-model`)
- `E/🦀️.rs`: `impl ExportCommands for BimCommand`
- `E/🖥️play-app/🔄️refresh-scope/🦀️.rs`: re-exports `checked`, `download`
- `E/📦️packages/🦀️rust/{Cargo.toml, 🪞️mirror/🦀️.rs}`
- `🏢️model/📦️packages/🦀️rust/{Cargo.toml, 📜️script.ts}`, `🏅️standards/🔖️1/📦️packages/🦀️rust/Cargo.toml`
- `A/🔮️oracles/🔣️.json`: one production-package row

## Deviations from the plan

- The `Work` types are generic (`ModelExportWork<A>`), and `-bim` names them by type aliases for `BimModelApp`. With only the impls generic, calls such as `work.terminal_is_empty()` in the existing tests would be ambiguous. Play-app and tests need no change.
- The five bounds are one trait, `ExportHost`.
- The `🏢️model` package manifest got the dependency too, as it lists `-move-storey`.

## Open

- `📋️build-owners.json` is not in the copy: add the `semio-s-artifact-bim-model-export-commands` row (root `C/📤️export-model/📦️packages/🦀️rust`) or regenerate it.
- `Cargo.lock` is refreshed by the first build.
- Compile unverified, in particular: implied `Command: ExportCommands` bound from the `ExportHost` supertrait, the new crate's dependency list (`pack`, `pack-json` kept for derive expansions), unused imports.
