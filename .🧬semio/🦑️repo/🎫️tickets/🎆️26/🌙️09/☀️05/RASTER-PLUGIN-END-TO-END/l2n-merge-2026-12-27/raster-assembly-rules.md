# 🧾️ Raster assembly and describe rules, checked by reading (2026-12-27)

`python3 -I raster-assembly-check.py <tree>`. Result: **0 violations** in `~/.l/raster/check` (111 commands, 111 proofs, 10 factories) and in `~/.l/raster/second` (112, 112, 12). Nothing was changed. The first run on a tree with two proof rows or `HostOnly` beside another lane would report it; `importCubeFile` in check now has `Config` alone.

## Checked by script
| Rule (source) | Code |
|---|---|
| generated commands, declared actions, commands: no duplicate ids | `app-definition.invalid` |
| description, args, job classification, keybindings name declared actions; every declared one is classified | `app-definition.invalid`, `.interactive-job-classification` |
| tools are all referenced by the mode and the mode names only declared tools | `app-definition.invalid` |
| factory tool ids non-empty, unique, one factory per tool; publication contracts exactly those ids; lanes non-empty; `HostOnly` alone | `interactive-job.publication-contract`, `.owner-*` |
| every lane has its preparation factory or window owner | instance construction |
| proofs equal the migrated generated commands, one each, naming the registering factory | `plugin-assembly.cancellation-proof`, `-incomplete`, `interactive-job.catalog-*` |

## Checked by reading
- Proof contract equals the factory's `execution_contract` for every factory; no `execution_contract_of` override; all step budgets 7500 µs < 8000.
- Viewer: 4 tool ids, proofs and `WindowConfig` publications agree; window config owners registered.
- Fault notices: 251 entries, unique codes of at least three segments, German and English non-empty with equal placeholders (checked on check).
- Argument ids unique per action; six distinct panel tab ids with a `body_key`; second's `psdImportReport` dialog submits `undo`, which is declared, and has no choices.
- No tutorials, introduction, named layouts, utility groups, media receipts.

## Could not be checked by reading
- Declaration-tree preflights: native snapshots, document codec bindings, schema and inference descriptors and services, languages, format descriptors, io registry (cross-crate macro output).
- Plugin builder: action sets, surface dependency gate, bounded job kind capacity, contributions, hosted artifacts.
- Descriptor encoding and its size budgets, example documents, `app_schema`, generated argument schemas of `app_commands!`.
- Whether each handler emits only into its declared lanes: a runtime refusal, not an assembly error.
