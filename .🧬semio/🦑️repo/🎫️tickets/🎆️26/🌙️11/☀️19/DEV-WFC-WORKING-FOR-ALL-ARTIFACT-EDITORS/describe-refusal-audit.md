# Describe-time and registration-time refusal audit, `semio-hub-wfc-component`

Date: 2026-12-22. Read-only. Nothing was built or run except local Python text checks over the sources and the committed descriptor JSON.

## Result

No violation found by reading. This is not proof that `describe()` succeeds: see "Not determined".

## Method and limits

- Scope: `describe` export -> `plugin_exports!` -> `PluginRuntime::new` -> `plugin()` / `PluginBuilder::try_build` -> declaration tree -> `try_build_definition` -> `describe_plugin`.
- Data: the working tree as of 03:10 on 2026-12-22 (grid3d `✏️editor/🦀️.rs` and wfc2d `🧭️dispatch-and-artifact-editor/🦀️.rs` changed at 03:03 and are included).
- Delta baseline: commit `95907161be5b` (2026-12-17 04:24) and its `🌎️hub/🧩️compositions/🀄️wfc/🧩️component/🔣️.json`. Rows unchanged since then are accepted on the strength of that descriptor, not re-derived one by one.
- Caveat on the baseline: that JSON already lists grid2d `change-solver`, while the grid2d window source in the same commit did not yet declare it. So the JSON was emitted from a newer tree than the committed source. Also `🧩️component/🛂️.descriptor.semio` differs from the commit (402343 -> 359587 bytes).

Paths below: `P` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`. Apps: E = editor, V = viewer.

## Rules

| # | Rule and location | bitmap E | grid2d E | wfc2d E | grid3d E | wfc3d E | 5 viewers | Evidence |
|---|---|---|---|---|---|---|---|---|
| 1 | Fault notice table valid, else `panic!`: `P/📜️declaration/🌳️tree/🦀️.rs:131-136`, rules in `🧰️framework/🔨️modules/🎠️kernel/📜️history/🦀️.rs:685,713` | pass, 27 rows | pass, 4 | pass, 13 | pass, 9 | pass, 7 | pass, no table (0 in baseline) | Script: 3 or more valid segments, unique codes, both texts non-empty, equal placeholders. The caller also reports the TypeScript twin passing. |
| 2 | Cancellation controller id equals app id: tree `:140-146` | pass | pass | pass | pass | pass | n/a | Proof macro controller ids read per app. |
| 3 | Every proof row valid and unique, tool in `TOOL_JOB_IDS` ∩ migrated: tree `:147-156` | pass, 26 | pass, 32 | pass, 25 | pass, 27 | pass, 27 | pass, no proofs | Script: proof list equals `TOOL_JOB_IDS`, no duplicates. All ids migrated in baseline except grid2d `change-tile-symmetry`, declared at `🔲️grid/🦀️.rs` `commands()`, which sets `Migrated`. |
| 4 | No migrated job tool without a proof: tree `:160` | pass | pass | pass | pass | pass | pass | Same sets. |
| 5 | No `Unclassified` action or command: `try-build-definition/🦀️.rs:489` (`build_definition:597` panics) | pass | pass | pass | pass | pass | pass | Only new rows since baseline are grid2d's two commands; both `Migrated`. No builder-chain classification lines changed. |
| 6 | Arg ids unique, `Select` has options: `P/🏗️builder/🧩️app/📐️specs-and-validators/🦀️.rs` `validate_arg_defs` | pass | pass | pass | pass | pass | pass | Only new arg lists in source are grid2d `change-solver` (6 unique ids, 3 and 4 options) and `change-tile-symmetry` (`id`, `symmetry` with 7 options). |
| 7 | Windows, modes, layout, tools, utilities, interactions, keybindings, panel tabs, dialogs, tutorials, media ports, scope violations: `try-build-definition/🦀️.rs:23-595` | pass | pass | pass | pass | pass | pass | The rule file is unchanged since baseline, and no declaration lines of these kinds changed in any wfc editor or viewer source. No viewer source changed. |
| 8 | Surface id and `document_schema` equal dialect and codec: tree `:265,:275` | pass | pass | pass | pass | pass | pass | Ids and schemas unchanged since baseline. |
| 9 | Conflicting io entry fidelity: tree `:295` | pass | pass | pass | pass | pass | pass | No io entry declaration changed. |
| 10 | Native snapshot provider and SQL schema valid, no conflict: `🚪️io/🧭️io-mechanism/🦀️.rs:184-215` | pass | pass | pass | pass | pass | n/a | No `.sql` file changed. Bitmap only changed row encoding in the snapshot provider, not the schema. |
| 11 | Schema and inference descriptor conflicts: `🧬️schema/📇️registry/🦀️.rs:795,763-779` | pass | pass | pass | pass | pass | pass | One scope per artifact. Editor and viewer share it. Inference descriptors and routed metadata unchanged. |
| 12 | Language spec id conflict: `🗣️dsl/🗣️idiom/🦀️.rs:203` | pass | pass | pass | pass | pass | pass | Compares specs only, parses no grammar. Ids unchanged. |
| 13 | Mutation roster conflict between editor and viewer: `P/📜️declaration/📇️registration/🦀️.rs:304-325` | pass | pass | pass | pass | pass | pass | Both use the same `Mutation` type. New `change-solver` / `change-tile-symmetry` leaves are therefore identical. |
| 14 | Package id, label, version: `P/🏗️builder/🦀️.rs:681` | plugin-wide pass | | | | | | `semio:wfc` matches plugin `wfc`. |
| 15 | Artifact kind id non-empty schema, same id same spec: builder `:751,:755` | pass | pass | pass | pass | pass | pass | Editor and viewer take the artifact's one spec; unchanged. |
| 16 | Surface dependency breach: builder `:832` | pass | pass | pass | pass | pass | pass | All dialects are `s.wfc.*`, owned by plugin `wfc`. |
| 17 | Receipts, components, action sets, jobs, contributions, host media and flows, schema documents | plugin-wide pass | | | | | | wfc declares none. |
| 18 | Mounted owner policy within u32: `🏇️mounted-owner/🦀️.rs:72` | plugin-wide pass | | | | | | Largest value is 16 MiB. |
| 19 | Factory registration: exact keys, publication set equals `TOOL_IDS`, non-empty lanes: `P/📜️declaration/👷️job/🧾️bounded-proof-and-factory-registry/🦀️.rs:89-` (runs when a factory is registered, not necessarily at describe) | pass, 26 | pass, 32 | pass, 25 | pass, 27 | pass, 27 | n/a | Script for set equality. Lane contents were seen for grid2d; the others use one-lane route helpers. |
| 20 | Tool run definition (`ToolRunDefinition::validate`, `⏯️tool-run/📐️definition/🦀️.rs`) | pass | pass | pass | pass | pass | n/a | Not called by the app builder. The new `total` counter is unique and 4 of at most 9. |
| 21 | Examples at registration: `ExampleSource::into_example_definition` | pass | pass | pass | pass | pass | pass | Moves strings only, parses nothing. |

## Observation, not a refusal

grid3d gained a `ChangeSolver` mutation but declares no `change-solver` editor command and lists no such tool. No describe-time rule requires one. It may be a missing feature.

## Not determined

1. Lazy registry conflicts that depend on process-global state (schema export mirror, codec bindings, native snapshot identity and `pack_schema_hash`, format descriptors). The inputs looked unchanged, but the conflict functions were not evaluated against actual values.
2. SQL schema parse and provider identity (rule 10) rest on "unchanged since baseline", not on parsing.
3. The five inference factory registrations on the `ActionBus` (`register_inference_factories`): no diff line touches keys, contracts or registration, but `register_once` validation was not read.
4. Mutation input schemas of the new leaves: the compiler records a refusal instead of panicking; whether any leaf is refused was not checked.
5. Anything only execution shows: descriptor encoding limits, allocation or stack exhaustion, panics inside derive-generated code.
6. Whether the baseline descriptor really matches a tree on which `describe()` succeeded (see the caveat above). Rules 7, 8, 9, 11 and 15 rely on it.
