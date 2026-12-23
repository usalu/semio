# Grouping: design, ready to implement (nothing built, no schema touched)

S = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`, E = `S/✏️editor`.

## Records
`ModelSnapshot.groups: map id -> Group { name: String, members: ordered set of element ids }`.
Members are placed elements (the collections of the clipboard's `CARRIED` list that have an id of their own: walls, curtain walls, columns, beams, slabs, ceilings, roofs, stairs, railings, ramps, components, MEP elements, spaces). Not grids, openings, sweeps, views or library entries.

Invariants, checked by the mutation and by the model rules:
- flat: a group never holds a group;
- an element is in at most one group;
- a group has at least one member; the last member leaving removes the group;
- every member exists.

## Mutations (event sourced, one undo step per action)
| Leaf | Payload | Diff | Inverse |
| --- | --- | --- | --- |
| `create-group` | id, name, members | adds the group; members in another group leave it (and empty groups go) | `delete-group` of the new one, then re-create what was changed |
| `set-group` | id, name?, add[], remove[] | changes name and members as deltas | `set-group` with swapped deltas, or `create-group` if it was removed |
| `delete-group` | id | removes the group, elements stay (ungroup) | `create-group` with the old name and members |

`delete-elements` (existing leaf) additionally drops the deleted ids from groups and removes empty groups; its inverse restores the memberships.
Members are sent as add/remove deltas, never as a whole list, so two editors do not overwrite each other.

## Selection
- A click on a member selects all members of its group (one helper `expand_groups(snapshot, ids)` used by click, box select and outliner).
- "Edit inside": double click on a member, or `Enter` with a group selected, sets `entered_group` in the window transient (ephemeral local). Clicks then pick single members; other elements are not pickable. `Escape` leaves. A notice line names the group and how to leave.
- Ctrl/cmd click toggles the whole group, or the single member while inside.
- Hidden members: the group selects only what the window shows (the rule of `dispatch_on_shown`). Hiding a group hides its members; no hidden flag on the group.

## Operations
| Action | Effect on groups |
| --- | --- |
| copy, paste, paste in place, duplicate | a group whose members are all in the clipping is copied as a new group (name kept, new id, new member ids). A partly copied group makes loose elements |
| mirror keeping the original, array, copy repeating | the same, one new group per copy |
| move, rotate, mirror in place, align | no group change |
| copy to storeys | one new group per target storey; a group spanning storeys is copied whole, keeping the storey offsets |
| delete | deleted members leave; empty groups vanish |
| delete storey | through `delete-elements` semantics |
| split wall | the new half joins the group of the original |
| create inside an entered group | the new element joins it (same history row) |
| ungroup | `delete-group`; elements and selection stay |

Hosted openings, sweeps and overrides are not members. They follow their host in every operation, as today. A hosted railing is a member only if it was selected; when its host is grouped and copied it is copied with the host but not added.

## Two people at once
- Add/remove deltas merge; both additions survive.
- Both group the same element: the later event wins, the element moves, an emptied group vanishes. No error.
- Adding to a group another author deleted: `set-group` on a missing group is refused (`bim.group.missing`); the author sees the notice and can group again.
- Adding a member another author deleted: that id is skipped.
- Renames: last event wins.
- Entered group deleted by another author: the window leaves it with a notice.

## Undo
Each command emits one history row. Undoing `delete-elements` restores elements and memberships. Undoing group-on-top-of-group restores the earlier groups.

## Commands and UI
| Command | Key | EN / DE |
| --- | --- | --- |
| `groupSelection` | mod+g | Group / Gruppieren |
| `ungroupSelection` | mod+shift+g | Ungroup / Gruppierung aufheben |
| `removeFromGroup` | none | Remove from group / Aus Gruppe entfernen |
| `enterGroup`, `leaveGroup` | Enter, Escape (no new binding where those already dispatch) | Edit group / Gruppe bearbeiten |

Check mod+g against the shell bindings in the completeness test before adding. Entity table row `group` (icon to be drawn), outliner section "Groups / Gruppen" with rename and delete (= ungroup), properties: name and member count. The pickers list groups through the entity table.

## Refusals (EN and DE)
- `bim.group.too-few`: group needs at least two elements.
- `bim.group.not-groupable`: the selection holds nothing that can be grouped.
- `bim.group.missing`: the group no longer exists.
- `bim.group.none-selected`: nothing selected belongs to a group.

## IFC
- Export: one `IfcGroup` per group (name, `ObjectType` = `SemioGroup`, GlobalId from the group id) with one `IfcRelAssignsToGroup` to the member products, in IFC4 and IFC2x3. `ObjectType` keeps them apart from area schemes and design options, which are `IfcGroup` too.
- Import: every `IfcGroup` of `ObjectType` `SemioGroup`, and plain `IfcGroup`s without a type the importer already knows (not zones, systems, area schemes, options). Members that did not import are dropped; an element in two groups stays in the first, reported in the import notes; nested groups are flattened into their members, reported.
- `IfcElementAssembly` is not written: a group is a selection, not a physical assembly.

## Schedules
Every element schedule gets an optional computed column `group` (the name, empty without a group), EN "Group", DE "Gruppe". Read from the snapshot in the live path (`schedules/live`) and not in `rows::computed`. Not editable in the first step.

## Files
- Schema: `S/🧬️schema/📸️snapshot` (record, JSON, proto, GraphQL, TS, rust), `🔺️diff`, three new leaf folders under `🧬️mutations` with the full footprint of `🎪️set-roof-type-of` (schema JSON, diff, inverse, mutation, package crate, mutations `🦀️.rs`/`🔣️.json`/`🛰️.proto`, text grammar, binary protocol, oracles, `🏙️mutate-model-1-any` feature and test, Cargo manifests, both `Cargo.lock`, dev catalog receipt), `💣️delete-elements` diff and inverse.
- Rules/diagnostics: membership invariants.
- IO: new `📤️export/🏗️ifc/👪️groups`, `📥️import/🏗️ifc/👪️groups`, sqlite and natural-file collections if they enumerate maps.
- Editor: entity table, `📋️clipboard` (`CARRIED` plus group copy in `place`), `🧵️gestures/🎯️select` (expand, enter), window transient, new `🎮️commands/👪️groups`, `🦀️.rs` rows, args bridge, manifest, keybindings, terminology, fault notices, refresh-scope fixture, outliner.
- Schedules: column catalogue and live rows.
- Tests: one fixture `🧫️fixtures/🔣️.json` with create, move between groups, delete members, copy, storey copy, concurrency cases; IFC round trip checked with a third-party reader in the oracle suite; schedule column.

Owners to coordinate with: inferences/schedules, IFC exchange, gestures (picking).
