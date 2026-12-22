# grid3d: `changeSolver` editor command

Status: written, **uncompiled and untested** (no cargo / wasm build allowed in this run).

## Problem
The schema had `ChangeSolver` and the artifact panel already dispatched the action `changeSolver`, but the editor declared no such command, so every solver row of the panel was dead.

## Registrations (mirroring `changeSeed`)
- `Grid3dEditorCommand::ChangeSolver` (dsl key `changeSolver`); op binary is the derived codec.
- `command_id`, `GRID3D_RETAINED_TOOL_IDS` (= `TOOL_IDS` / `TOOL_JOB_IDS`), `GRID3D_PUBLICATION_CONTRACTS` (artifact lane), `bounded_first_step_tool_proofs!`.
- `command_from_action` (via `solver_command_from_args`), reducer arm (via `solver_from_command`).
- `grid::commands()` (en/de label) and `action_args` form, `action_describe` (en/de).
- Four fault notices `wfc.grid3d.solver.{missing-argument,invalid-argument,unknown-heuristic,unknown-restart}`; table size 9 -> 13.
- Language-neutral fixture `editor/tests/fixtures/action-arguments`: one accepted case plus `refusals`.

## Behaviour
`heuristic`, `restart`, `maxAttempts` are required. `maxBacktracks` empty means unlimited. `restartBase` / `restartFactor` default to 1 / 2.0 (as grid2d) and are dropped when the restart kind does not take them. Admissibility (`maxAttempts >= 1`, factor > 1, base >= 1) stays the mutation's own `mutation.*` refusal.

## Also fixed
`example_load_mutations` now restores the example's solver settings, which matters now that they are editable. (grid2d's `example_load_mutations` does not carry solver settings either and was left unchanged.)

## Generated descriptor
`🌎️hub/🧩️compositions/🀄️wfc/🧩️component/🔣️.json` and `🛂️.descriptor.semio` are committed generated output and were not edited. Regenerate with `repo ./📜️script.ts components describe wfc` (`repo run workspace:components describe wfc`), which compiles the component.

## To verify
Run the grid3d editor crate unit tests, then the describe command above.
