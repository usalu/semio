# Stdio artifact tree

Verified: no stdio source declared a panel tab (grep for PanelTab in the stdio plugin was empty), so the shell fell back to its empty artifact tab.
83 editor sources (`Editor::builder`) in 37 artifacts; `idf` has no editor, `inventory` is a registry, not an artifact.

Shared kit
- Tab, interaction domain and `artifact_tree_with`: `✏️editing/🌳️artifact-tree` (declared inside `snapshot_edit_actions_with`, which every editor but png calls; png calls `artifact_tree_with` itself).
- Windowed read-only tree, adapter trait and generic adapter over `SnapshotDetailsProvider`: `✏️editing/🪟️details/🌳️artifact-tree`.
- Each editor `render` answers `ARTIFACT_TREE_BODY_KEY` with `render_artifact_tree_snapshot` (schema-resolved snapshot value) or `render_artifact_tree_provider` (ifc, wav own providers).

Tests: fixture `🪟️details/🧪️tests/🧫️fixtures/🌳️artifact-tree/🔣️.json` validated against serde_json; laws in `🔬️unit/🌳️artifact-tree-laws`; coverage law in `🏗️assembly` tests.

## Per-artifact specs (verified by reading, not yet compiled)
- One table, `🪟️details/🗂️artifact-tree-specs`, keyed by the controller id kind (`semio/<subset>` for the semio family). Kept in one place because 48 rows of one identical shape belong next to each other (CLAUDE.md: repeated code stays close) and one law validates them all against the snapshot schemas; the cost is that specs are not literally beside each artifact's schema.
- Every field path and label field was checked against the `📸️snapshot/🔣️.json` schemas by a script (`dwg drawing` is an opaque object in the schema; its fields were read from `DwgLogicalDrawing` in Rust and are the one allowlisted exception, itself guarded by a law).
- Fixture generator: `🧪️tests/🧫️fixtures/🗂️artifact-tree-specs/gen.py` (input script) plus `hand.json`; one case per spec kind, oracle serde_json counts.
- Mutation: another agent renamed `snapshot_edit_actions_with` to `snapshot_edit_commands_with` while this ran; the artifact tab call survived in it.

## Exact field casing (read from the derive)
- `ToValue`/`FromValue` (`🌱️value/✨️derive/⚙️expansion`, law `🧪️tests/🐫️variant-field-casing`): a container `rename_all` cases only the container's own fields; an enum variant's named fields stay verbatim (snake_case) unless `rename_all_fields` or the variant's own `rename_all` says otherwise.
- Consequences, now exact in the engine (no case-insensitive lookup left): the retained XML arena node `{nextSibling, value}` is camelCase (a struct) but its tagged `value` carries `first_child`, `first_attribute`, `attribute_count` (variant fields of `RetainedXmlNodeKind`, which sets no `rename_all_fields`). Plain `XmlNode`/`HtmlNode`/`JsonValue` variant fields are single words, so casing cannot differ.
- All spec paths and label fields match the schema property names byte for byte (script run, and the law compares exactly).

## State
- Old `snapshot_edit_actions_with` is gone from the coverage law (it accepts `snapshot_edit_commands_with` and `artifact_tree_with` only).
- pdf kits (`🧰️kit/🧾️pdf14`, `🧾️pdf17`) re-read: arm and compiled contract test are intact next to the other agent's `definition.commands` change.
- Full set not started; smoke2 (shared contract crates, docx-base, svg, json) is the only run.

## Aligned with the framework law `assert_artifact_panel_tree`
Differences list of `artifact-panel-law.md` against stdio, and what changed:
- Root rule (`tree`), descendants only `treeSection`/`treeItem`, activation verbs resolving to View/Interaction in the editor's own definition, entity args: now the framework's own assertion, not a copy. Every stdio editor test projects the rendered body with `artifact_app_laws::project_and_retire_fixture_tree` and calls `artifact_app_laws::assert_artifact_panel_tree(&definition, &projection)` (81 editor tests plus the two pdf kit macros). `semio_plugin::artifact_app_laws` is reachable because every editor crate already enables `artifact-app-testing` in its dev-dependencies.
- `check_artifact_tree_contract` can not call the law itself: the contract helper lives in a normal (non-test) crate and the law exists only behind the SDK's `artifact-app-testing` feature. It therefore keeps stdio's own half and returns the rendered body: manifest (Workbench artifact tab, `ARTIFACT_TREE_BODY_KEY`, no tab children, tree interaction domain), `E::render` on the reference document, non-empty body. Its former private "only tree rows" walk was removed (the framework law covers it, including rejected children through the projection).
- The stdio kit renders no row activation at all (selection runs through the tree's `interactionSelect` domain binding), so the law's activation rules hold vacuously for stdio today; they bite as soon as an adapter adds a row target.
- Fixture `🪟️details/🧪️tests/🧫️fixtures/🌳️artifact-tree/🔣️.json`: every case carries `expectFindings: []` (checked through `artifact_panel_tree_findings` on the projected body of each fixture document) and `plantedRows` holds a mutating row behind an entity target that the framework law must report as `activation-kind`.
- Coverage law now also requires `artifact_app_laws::assert_artifact_panel_tree` in each editor source.

## Import and visibility check (by reading)
- Builder traits: the kit and spec modules only call builder methods through the details crate root's `use semio_plugin::{Buildable, HasBase, HasChildren}`, which `use super::*` brings in; nothing uses a trait method from a module without that glob. The editing crate's tab file calls only inherent methods and struct literals.
- Sibling-private items: `ProviderArtifactTree::resolve` and `::scalar_text` were private across the kit/specs module boundary and are now `pub(crate)`; everything else the specs module takes from the kit (`artifact_tree_say`, `ArtifactTreeRow`, `ArtifactTreeAdapter`, `ProviderArtifactTree::new/titled`) and the labels module (`error`, `label`, `text`: `pub(super)`, visible in the whole details tree) is public or tree-visible.
