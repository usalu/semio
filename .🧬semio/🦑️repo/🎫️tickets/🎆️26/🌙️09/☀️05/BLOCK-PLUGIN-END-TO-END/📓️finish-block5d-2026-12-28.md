# 🖐️ Block 5D editor: finish pass, 2026-12-28

Paths are relative to `✏️s/🔌️plugins/🧱️block/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/`.
No Rust was compiled or run. rustfmt is missing for the pinned toolchain; the edited Rust files only passed a tree-sitter parse.

## Root causes

| Symptom | Cause | Change |
|---|---|---|
| `setCamera` dropped | no window kind declared it, config was empty | world window declares `setCamera`; `SetCamera` command; `Block5dConfig.camera`, two config mutations, config store preparation |
| Plan off-camera | scene used the stored `camera2d` (puzzle layout coordinates) | `Canvas2dFraming` over part and grips; revision follows the part, so grip edits do not move the view |
| World zoomed in | authored `camera3d.zoom` (up to 3) multiplied the fitted perspective | authored pose publishes zoom 1; a kept camera keeps its own |
| Raw actions in menu | every command was palette-visible | internal commands hidden, user commands named |
| Name/Label edits lost | blur input bound `Trigger::Change` | `Trigger::Commit` (finding of the sibling agent) |

## Added

- `✏️editor/🧩️entities/🦀️.rs`: patch, create, cascade delete, duplicate, copy fragment, paste.
- Commands `patchEntity`, `removeEntity`, `deleteSelection`, `duplicateSelection`, `addRepresentation`, `addCompatibilityRule`, `addAttribute`, `addAuthor`, `setCamera`.
- Inspector sections: selection (grips, grip kinds), part details, representations, rules, attributes, authors.
- Context menu, keys `g`, `shift+g`, `mod+d`, `delete`, `backspace`, clipboard hooks, localized refusal notices, Plan selection marks and empty state.

## Audit findings checked

- 1, 2, 4, 5, 8: confirmed, addressed. Camera2d, scale-camera and representation-attribute mutations are still never emitted.
- 3 (`importMesh`): confirmed, NOT done. Inline meshes already import through `importSnapshot`; the host-verified large file route needs the 3D picker pipeline.
- 6 (4096 limit): confirmed; edits are now refused with a notice, view and export commands keep working. The limit is not lifted.
- 7 (semio/v1 unreachable): false. `🚪️io/🦀️.rs` registers `export_hubs` and `import_hubs`.
- 9: `✏️editor/🧩️entities/🧪️tests/🟦️.test.ts` checks every command against its surfaces.
- Empty example id: kept. An existing law requires `""` to load the empty document. Unknown ids load nothing and now raise a notice.

## Tests

- `repo tools exec --light bun -- test` on the new `🟦️.test.ts` (5 pass) and the board `🟦️.test.ts` (2 pass).
- New, not run: `✏️editor/🧩️entities/🧪️tests/🦀️.rs` over `🧫️fixtures/🔣️.json`.
- Extended, not run: `every_command` rows, the inspector commit-trigger assertion.
- `🧪️tests/🟦️world5d.test.ts` (plugin root) does not load: missing framework module `⌨️editor-input/menu.ts`.

## Open

- Compile and run the Rust tests; `Cargo.lock` needs the two new editor dependencies.
- Representations and rules are edited from inspector lists, not selectable: the interaction law pins the granularities to grip and gripKind.
- No document search, no rows/actions in the artifact tree, no drag of grips in either window.
- Color picker of the part and kinds: verify the host's `Change` trigger in the served build.
- Nothing was checked in a browser.
