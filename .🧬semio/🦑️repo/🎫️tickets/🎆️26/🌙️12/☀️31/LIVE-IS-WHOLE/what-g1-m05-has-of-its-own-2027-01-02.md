# What g1-m05 has of its own (2 January 2027, 08:25)

Read only; nothing on g1-m05 was changed. All copies lie in `texts-of-g1-m05/` of this ticket, under the first 16 characters of their sum; `list.tsv` there gives path, whole sum and time.

## It is not silent

Files below `🛂️manifest` were written there on 1 January between 09:32 and 11:57 and on 2 January at 02:03. Its last list is older than that. Who or what wrote them is not known to me.

The framework file `🧰️framework/📦️packages/🦀️rust/🦀️.rs`: `4607da80…` in its last list, `5fc4ecd317c9032d…` at 08:15 today (written 2 January, 02:03). The older text is not secured anywhere that I know of.
`🎭️present/📦️resources/🦀️.rs`: `89041392b277…` in the list and now the same.

## The 15 names live does not have

| Name | What it is | Written there |
|---|---|---|
| `ActionArgNumberPresentation`, `…Presentations`, `…PresentationsBy`, `ActionArgPresentationAlternative`, `ActionArgPresentationCase`, `SelectedActionArgNumberPresentation`, `validate_number_presentations_by` | Own feature: numbers shown and entered in the unit a person chose (SI, mm, US), the stored value unchanged | 1 January 11:27 to 2 January 02:03 |
| `effective_action_args_with_unset`, `transition_staged_action_arg` | Belongs to it: a field whose meaning changes clears what depends on it | 1 January 11:55 |
| `ViewScope`, `ViewRoots`, `ViewWindowIncarnation` | The view a host hands to a window, with the unit choice and a number for each living window | 1 January 09:32 (`ViewWindowIncarnation` already on 28 December) |
| `UiWindowTarget` | Passed on from `kernel_ui`; its definition is not read yet | not read |
| `INFERENCE_ARTIFACT_PACK_BASE64`, `IoEntryDirection` | OLD by history: git knows both, last touched on 23 December | |

The first 13 appear nowhere in git's history of `🛂️manifest`, the kernel and the framework package. The feature has its own schemas, fixtures and tests there, in Rust and TypeScript.

## Not to be taken whole

The same files there lack things live has: in `action-arg-definition` the ports for a pasted picture, the picture original, the picture bounds and a dropped file; in `layout-and-action-resolution` `args_require_staged_form` and `window_kind_action`; in `view-model` `copy_extent`. So this is a join by hand, a set of its own, after the sieve.

## Does live have it under another name?

Not in the framework: the names `UnitSystem`, `unit_system`, `numberPresentation` and `window_incarnation` gave hits only in the NORM plugin, which has a unit choice of its own. The list of hits was cut at twelve files, so other plugins are not ruled out. The framework on live does know a fixed shown unit per field (`displayUnit`, `displayFactor`), not one chosen by the person.

## Sets not landed yet that carried the word for its texts

The word was taken back on 2 January, about 08:21. The texts there, read at 08:22:

| Set | Text there | Compared with what was read for the set |
|---|---|---|
| joined-again-last-picture | `🌐️World3dHost/🟦️.tsx` c20f66117122 | the same |
| joined-again-draw-watch | `🧊️instance-node/🟦️.tsx` 348f4373967d | the same |
| joined-after-the-waves | `🧩️content-hosts/🟦️.ts` ff6b71eefe90 | the same |
| section-plan-leaves-out-faded | `📏️modelling/🟦️.tsx` 07d3ff284fa1 | the same |
| shard-custody-with-its-lock | `🧵️shard/🦀️.rs` 59e4922a1eac, `Cargo.lock` fa13604e64aa | not read for the set before; see the record in its stage |

## Own work in the texts behind the five sets (section-plan-leaves-out-faded is on live since 07:16, four wait)

Counted with `lines-never-on-live.py`: lines the set lacks, and of those the lines no version of that path ever had, neither in git since 1 November nor in any sent version.

| Text there | Lacking in the set | Never on live | What it is |
|---|---|---|---|
| `📏️modelling/🟦️.tsx` 07d3ff284fa1 | 166 of 704 | 122 | labels in the 3D view that give way to each other, and show again near the pointer |
| `🧊️instance-node/🟦️.tsx` 348f4373967d | 64 of 450 | 21 | telling a tap from a drag on an object; a report of what was drawn |
| `🧵️shard/🦀️.rs` 59e4922a1eac | 27 of 98 | 13 | an owner for an actor not yet published; the mirror of a child's jobs, which live has in `mirror-child-jobs.rs` |
| `🧩️content-hosts/🟦️.ts` ff6b71eefe90 | 2 of 283 | 2 | the words "Fit view" and "Alles einpassen" |
| `🌐️World3dHost/🟦️.tsx` c20f66117122 | 136 of 507 | 31 | a keyboard paste lands at the pointer on the ground; the controls for "Fit view" and picture export; the drafts while placing |

All five are copied here. None of it is carried by the sets; it is work for the side-by-side reading, renderer first.

## Who else knows the 15 names

The framework file of eleven more Macs, read at 08:25 (g1-m09, g1-m13, g1-m19 gave no answer): only g1-m12 has the two old names, nobody the other 13. Of all sent versions of the manifest, the UI modules and the framework file, only the two old names occur, last on 23 December. By this search the work exists on g1-m05 alone.

## Found later

`📦️dependencies/💾️storage/🟦️.ts` 379f98b7a582: on Windows a binding is tried again when only the time of a shared folder changed; it needs `🧾️incremental/🔁️shared-root/🟦️.ts`, which is not read yet.
