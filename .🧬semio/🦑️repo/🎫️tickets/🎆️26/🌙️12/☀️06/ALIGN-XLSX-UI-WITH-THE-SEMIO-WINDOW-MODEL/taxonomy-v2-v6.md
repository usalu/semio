# Taxonomy findings V2 to V6

Source: [xlsx-philosophy-audit.md](xlsx-philosophy-audit.md) rows 24 to 28. Paths: `FW` = `🧰️framework`, `MAN` = `FW/🔨️modules/🛂️manifest`, `XLSX` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base`, `CONTRACT` = `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract`.

## Premise correction

`SelectionSpec.broadcast` (`FW/🔨️modules/📡️replication/📡️wire/🕹️interaction/🦀️.rs:80-92`) mirrors a domain's selection to peers as presence. It never decides which windows share a selection. An interaction domain's selection is already one per-user state that every window referencing the domain shares. The audit read the flag as window scope, which is why V2 to V4 looked inconsistent. The real gap was that no declaration said which app-wide slot owns the domain, so the values stay (`worksheets` false, `cells` true, `artifact-tree` true) and each one is now documented.

## Framework change (schema first)

New declaration `AppDefinition.scopes: AppScopes` (omitted from the wire while empty):

- `ambientTools`: app-wide Tools that are always on and listed by no mode, so they never show in a toolbar. Mode tools stay in `tools`.
- `interactionOwners`: `{ interactionId, owner }`, owner is `tool(id)` or `utility(id)`. Exactly one per interaction.
- `panelSlots`: `{ panelTabId, slot }`, slot is `tool(id)` (hosts that Tool's UI) or `status` (app-wide shell status: operation progress and cancellation). Exactly one per custom panel tab.
- `AppDefinition::scope_violations()` reports `interaction-unowned`, `interaction-owner-duplicate`, `interaction-owner-dangling`, `interaction-owner-tool-missing`, `interaction-owner-utility-missing`, `panel-unslotted`, `panel-slot-duplicate`, `panel-slot-dangling`, `panel-slot-tool-missing`, `ambient-tool-collides`, `ambient-tool-duplicate`, `ambient-tool-unused`. Panels whose body key starts with `framework.body.` (history, tool run) are framework rendered and need no slot.
- The app builder rejects dangling and duplicate references at build time (`BUILDER_SCOPE_CODES`). Completeness gaps are not rejected at build time, because XLSX appends interactions after `build_definition`.
- Builder methods `ambient_tool`, `interaction_owner`, `panel_slot` (app and editor and viewer builders).

## Decisions

| Finding | Decision | Declaration |
| --- | --- | --- |
| V2 worksheet pick | App-wide, so an app Tool. An exclusive mode tool would conflict with `selectCells`, so it is an ambient Tool `selectWorksheet` | `worksheets` owner `tool(selectWorksheet)`, `install_sheet_interaction` in `XLSX/📌️worksheet-pin/🪟️windows.rs`, in every editor and viewer. `broadcast: false` stays: each peer's sheet focus is private |
| V3 cell pick | App-wide, owned by the existing `selectCells` Tool: cell ids carry the relationship id, so every grid on the sheet shares the pick, and `arrayFormula` consumes it | `cells` owner `tool(selectCells)`, `install_interaction` in `XLSX/✏️editor/📋️clipboard/🦀️.rs`. `broadcast: true` stays (peers see the pick) |
| V4 artifact-tree selection | App-wide navigation Tool `artifactTree` (ambient) | `artifact-tree` owner `tool(artifactTree)` in `artifact_tree_with` (`CONTRACT/✏️editing/🌳️artifact-tree/🦀️.rs`), so every stdio editor gets it |
| V5 Activity tab | Not an app panel and not a Tool panel: it fills the `status` slot (app-wide shell status) | `activity::SLOT` and `.panel_slot(activity::BODY_KEY, activity::SLOT)` in the base, strict and transitional editors |
| V6 Artifact tab | Hosts the `artifactTree` Tool's UI | panel slot `tool(artifactTree)` on `framework.panel.artifact`, in `artifact_tree_with` |

## Files changed

Framework schema and types:
- `MAN/🧱️app-surface/🧭️app-scopes/🦀️.rs` (new), `MAN/🧱️app-surface/🦀️.rs`, `MAN/🧱️app-surface/🧬️app-definition/🦀️.rs`
- `MAN/🧬️schema/🔣️.json`, `MAN/🤖️generated/🪪️manifest/🟦️.ts` (edited by hand, `repo run @semio-tech/framework-rs:generate` was not run)
- `FW/📦️packages/🦀️rust/🦀️.rs` (re-exports)
- Builder: `FW/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️builder/🧩️app/🦀️.rs`, `…/🧱️builder-identity-and-modes/🦀️.rs`, `…/🏗️try-build-definition/🦀️.rs`, `…/🎬️actions-commands-and-tools/🦀️.rs`; `FW/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/🦀️.rs`, `…/🏗️surface-builders/🦀️.rs`
- `scopes: Default::default(),` added to 14 existing `AppDefinition` literals in test fixtures and the host registry (all with `fault_notices: Vec::new(),`).

Stdio contract and XLSX:
- `CONTRACT/✏️editing/🌳️artifact-tree/🦀️.rs`, `CONTRACT/🦀️.rs`, `CONTRACT/✏️editing/🌲️artifact-tree-view/🌳️artifact-tree/🦀️.rs` (the tree contract check now requires the Tool owner and slot)
- `XLSX/📌️worksheet-pin/🪟️windows.rs`, `XLSX/✏️editor/📋️clipboard/🦀️.rs`, `XLSX/✏️editor/📶️activity/🦀️.rs`, `XLSX/✏️editor/🦀️.rs`, strict `✏️editor/🦀️.rs`, transitional `✏️editor/🦀️.rs`

Tests and fixtures:
- `MAN/🧪️tests/🧫️fixtures/🧭️app-scopes.json` (15 language-agnostic cases), `MAN/🧪️tests/🔬️app-scopes/🦀️.rs`, `MAN/🧪️tests/🔬️app-scopes/🟦️.ts` (SQLite oracle)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🧪️tests/🔬️window-model-scope-laws/🦀️.rs` and `🔣️.json`, `📦️packages/🦀️rust/Cargo.toml` (new test target `window_model_scope_laws`)
- Ticket: `taxonomy-cargo.sh`, `app-scopes-oracle-run.py`, this report.

## Tests run

Through `taxonomy-cargo.sh` (resource guard, `MIN_DISK_GIB=12`, target `.cache/b/tmp/xlsx-taxonomy`, no `repo` CLI because it fails here):
- `semio-framework-manifest-app-surface --lib app_scopes`: `test result: ok. 2 passed; 0 failed` (fixture cases and value codec round trip).
- `semio-framework-manifest-app-surface --lib` (whole): `test result: ok. 99 passed; 0 failed`.
- `semio-s-artifact-stdio-xlsx --test window_model_scope_laws`: `test every_dialect_and_role_declares_each_interaction_and_panel_in_exactly_one_slot ... ok`, `test result: ok. 1 passed; 0 failed` (all six builds: no violations, owners and slots as the fixture lists).
- Regression: `xlsx-base` and `xlsx-strict` lib `artifact_tree_contract` tests ok (now enforcing the Tool owner and slot); `clipboard_laws` `test result: ok. 25 passed`; `edit_rules_laws` `test result: ok. 13 passed`.
- Oracle: `python3 -I app-scopes-oracle-run.py <MAN>` printed `15 cases checked, 0 disagree` (the SQL embedded in the bun test, run through Python's sqlite3).

## Remaining risks

- `bun` is not installed here, so `🔬️app-scopes/🟦️.ts` was only run through the Python SQLite harness, not through `bun test`.
- The generated manifest TS and the JSON schema were edited by hand; regenerate with the repo generator when `repo` works.
- Generated descriptors under `🌎️hub/🧩️compositions/🗄️stdio/**` embed app definitions and now differ (new `scopes`), so they need the existing descriptor regeneration.
- Other apps (about 70 editors and viewers) declare interactions and custom panels without owners and slots. The law (`scope_violations`) is enforced for XLSX only; adopting it elsewhere means adding the declarations per app.
- Ambient tools are declaration-only: no shell lists them and nothing activates them, so the status slot and ambient Tools do not yet change any rendering. The Activity body is still rendered by XLSX itself, not by the framework.
- The builder-level rejection of dangling and duplicate references has no dedicated unit test (the fixture covers the same rules through `scope_violations`); the `semio-plugin-app-builder` lib tests were not run.
- I ran one `check` through `xlsx-cargo.sh` by mistake, which used the shared `xlsx-align` target dir; no source or output of the other agent was touched.
