# Layout frame groups, 24 December 2026

`A` = `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any`, `E` = `A/✏️editor`, `S` = `A/🧬️schema`.

**No Rust was compiled or run.**

## Model and mutations

`Page.groups: Vec<FrameGroup { id, name, parent_id, frame_ids }>`, omitted when empty. Groups are ascending by id, frame ids ascending. `S/🧺️groups` holds the one rule set (refusals, result, queries), with a TypeScript twin.

| Mutation | Tag | Inverse |
|---|---|---|
| `group-frames {pageId, id, name, parentId, targets}` | 62 | `ungroup-frames` |
| `ungroup-frames {pageId, id}` | 63 | `group-frames` |
| `rename-group {pageId, id, name}` | 64 | `rename-group` |
| `set-page-groups {pageId, groups}` | 65 | `set-page-groups` |
| `join-group {pageId, id, targets}` | 66 | `set-page-groups` |

`delete-frame` of a grouped frame carries the normalised groups and inverts to `set-page-groups` plus `create-frame` (`x-semio-inverse-rows: fixed 2`).

Beyond the agreed model: `join-group` puts duplicated or pasted frames into the entered group. `rename-group` is new, because renaming through `set-page-groups` would overwrite a concurrent grouping. `parentId` on `group-frames` makes it the exact inverse of `ungroup-frames`.

Representations: Rust, TypeScript, JSON schema, proto, GraphQL, ebnf, g4, semio grammar, SQLite (`layout_group`, `layout_group_frame`), binary tags, oracle manifest, the two `.dsl.semio` assets. Retained preparation: `S/🧬️mutations/🧳️retained/🧺️groups` (single turn, quoted allocations).

## Editor

- Click, marquee, pointer down and Tab stepping select whole groups. Double click goes one level in. The entered group is derived from the selection; there is no new state.
- Escape (`leaveGroup`) selects the entered group, the next one clears. The framework's own clear-selection chord yields to an app binding.
- Canvas: outline around a wholly selected group and the group a hovered member stands for, a lighter dashed one around the entered group.
- Duplicating or pasting inside an entered group keeps the copy in it.
- `mod+g`, `mod+shift+g`; context menu; a Groups section in the document panel with inline rename (`renamePageGroup`).
- Align and distribute move a group as one box. Duplicate, Alt-drag, page duplicate, copy, cut and paste keep groups. The clipboard packet has a `groups` array.
- Framework: `ArtifactEditor::paste_emit_into` (new, defaults to `paste_emit`) hands a paste the interaction selection.

## Parent pages and IDML

- Parent pages have no groups.
- IDML export writes `<Group>` elements, nested, in both export paths. A group IDML cannot hold (members not neighbours in the paint order, on several layers, or fewer than two units) travels as a `semio:groups` page label, reported as `layout.export.groups-labelled`.
- IDML import reads elements (with their transforms) and the label. Dropped or pruned groups are reported, as are groups on master spreads.
- `replace-document`: the retained validator now checks page groups with the cold messages.

## Ran

| `repo test-file` | Result |
|---|---|
| `S/🧺️groups/🧪️tests/🟦️.test.ts` (d3-hierarchy, graphlib, Ajv) | 32 passed |
| `groups-canonical.test.ts` in this ticket (canonical suite) | 1 passed |
| `S/🧪️tests/🧳️retained/🟦️.test.ts` | 18 passed |

`repo typecheck` passed on the groups test, the canonical `run.ts` and the SQLite TypeScript.

## To run

- Model crate: `groups` tests.
- `layout-mutations`: `group_changes_commit_and_undo_through_the_store`, `every_kind_applies_and_is_undone_by_its_inverse`, `every_representation_names_every_kind`, `semantic_kinds_cover_every_variant` (65), `kinds_match_*`, binary tag round trip.
- `layout-mutations-frames`: the five new leaf tests, `delete-frame`.
- Validation: `group_laws_of_the_retained_validator_match_the_cold_ones`.
- Interchange: `idml_groups_round_trip_as_group_elements_and_label_what_they_cannot_express`.
- Clipboard `a_pasted_group_is_a_group_again_and_joins_the_entered_one`, panel `groups_are_nodes_under_their_enclosing_group_with_numbered_default_names`.
- `layout-diff`, clipboard crates, IO interchange and SQLite.
- Editor: `commands::group_selection`, `selection_scope`, `align_selection`, canvas, panels, `two_client`, `every_command` laws.

Shared corpus: `A/🧪️tests/🧫️fixtures/🧺️groups/🔣️.json`.

## Open

- The retained apply's final-graph reader does not feed groups to the validator; mutations validate them when they are decided.
- No TypeScript retained twin of the group mutations.
- `📐️mutate-layout-1` scenarios do not list the new kinds.
- No test draws the canvas outlines.
