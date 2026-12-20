# Generation2d Test Failures 1219b

Follow-up to `generation2d-test-failures-1219.md`. Native toolchain, one package at a time, `repo capacity run` (1536 MB, 1 cpu, `-j1`; a 3584 MB request was never admitted while the playground boot held the machine).

## Fixed and verified

| Target | Root cause | Fix |
| --- | --- | --- |
| `2d-mutations --lib` (`semio_payload_law_generation2d_mutation`): "ordered-map root must be explicitly retired" | `#[mutations(...)]` named no `retire_cold`, so the generated `Mutation::retire_cold` dropped `CreateGeneration` values and `ChangeGenerationValue` unretired | `retire_cold = Generation2dMutation::retire_cold` on the aggregate (`🧬️mutations/🦀️.rs`) |
| Same law: "inverse yields 2 row(s), the leaf declares 1" and the sum-of-inverses law for `delete-generation` | `create-generation` always selected the new generation, so restoring an unselected generation moved the selection, and the inverse needed an extra select row whose diff cannot equal the (selection-free) negative of the forward diff | `create-generation` with an explicit `index` restores in place and leaves the selection untouched (`➕create-generation/🔺️diff`, docstring); `delete-generation` inverse is `[select(id)?, create(at)]` (selection row only when the deleted generation was selected); schema declares `"x-semio-inverse-rows": {"fixed": 2}` |
| `2d-mutations --test generation-kinds` (`delete_generation_*::inverse_restores_before`) | Inverse rows are stored reversed (framework law applies `backward.reverse()`; kit tests use `.iter().rev()`), the three delete-generation tests applied them in list order | tests iterate `inverse.iter().rev()` |

Result: lib 12 passed, generation-kinds 40 passed.

## Fixed, not yet verified by a run
- `generation2d-pdf-export --lib` `the_bundled_example_is_a_one_page_pdf_1_4`: the eval of the bundled example answered `unknown kind: draw.shape.rect` / `draw.style.stroke` (printed from a throw-away debug test), because the pdf crate's unit test never installed the packaged draw operator set. The test now installs it exactly like `io/🧪️tests/🖼️edited-svg` (`register_linked_flow_extension_installer` + `install_flow_extension_manifest`); dev-dependencies `semio-os-flow` and `semio-s-plugin-flow-draw` added to the pdf package.

## Not resolved
- `2d-retained-source-laws --lib`: SIGABRT comes from `retained_provisional_scene_laws::original_procedural_scene_keeps_actual_read_and_closes_all_native_fields_with_one_fuel`: `native field projection lacks original Source` (`retained-clone/projection::admit_into`: `effect.work_source_turn().is_none()`) inside a scratch turn, then the `ScratchCaller` drop assert panics during unwinding (abort). It is framework job-context territory that a peer was refactoring live (new `📒️ledger` crate split out of `🧱️step`, broken for about 30 minutes) and that no longer matches the test's turn shape; the other tests in the target (`native_generation_overlays_equal_original_json_patch...` FAILED; `generation_fold_*` once ok, once spinning at 100% CPU) were not diagnosed.
- `2d-editor --test editor-routes` / `editor-routes_2`: no fresh run completed (queued behind the playground boot for more than an hour). The old log shows a stack overflow in the pinned 4 MiB `generation2d-window-camera-ownership-law` thread (SIGABRT of the whole binary) plus failures in every test that builds the fixture app.

## Editor run (g2d-agent-ed2.log, completed late)
- `editor-routes` aborts with `fatal runtime error: stack overflow` (the pinned 4 MiB camera-ownership thread); `editor-routes_2` has 24 failures.
- The failures sampled (`history_edit_inputs_resolve`, `document_lists_widgets`, ...) all end in the same close-witness panic as before the host migration: `registered fixture did not reach its exact terminal-empty witness ... FinalBackings ... RetirementDemand { release_bytes: 1955120 }` against a 1 MiB `maximum_release_bytes`. The quote is byte-identical to the first run, so the host migration did not change the owner that holds it.
- `FinalBackings` quotes `capacity * size_of::<T>()` of the first non-empty mounted backing (`🔌️plugin/🪜️maintenance-ladder/📥️staging/🔒️close-ladder/🧺️empty-backings`, list `mounted_backings!`). 1955120 = 80 * 24439 * 8-aligned, i.e. one backing whose element type is about 24 KB (or a multiple). Next step: print `size_of` of the app's command/event/mutation/outbox element types (a throw-away size test in the host crate was queued but never admitted, and was removed) and shrink the oversized by-value payload (box it) in generation2d, as generation3d does.
- The editor and retained-source targets were never re-run green; no full `--workspace` run was possible.
