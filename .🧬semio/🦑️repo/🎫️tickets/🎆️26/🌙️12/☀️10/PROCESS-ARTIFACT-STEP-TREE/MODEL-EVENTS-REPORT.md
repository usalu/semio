# Model and Events Report: process3d step input

## What changed
- `ProcessStep` has a REQUIRED `input: String` (stock id or `{stepId}#{index}`). `ProcessStepPatch.input` added. `piece_id`, `piece_producer`, `attachment_id` live in the model crate (`snapshot/document-records`).
- Existing documents are chains: first step input = stock id, each next = `{prev}#0`. All fixtures, examples, constructors, sqlite/text/binary codecs and flow converters updated (flow edges follow piece edges).
- New mutation `change-step-input` (own folder: schema, rs, diff, inverse, text opcode, binary tag 16, accepts fixture, enum and oracle catalog, python second implementation).
- `create-step` rejects consumed / unknown / producer-missing / producer-later inputs; `reorder-steps` rejects an order that puts a step before its input's producer; `delete-step` stays single-step. The fault helpers (`step_input_fault`, `step_order_fault`) live in `mut-steps` (`mutations/steps`), not the model crate.
- Editor: explicit input at every call site; model helper `process3d_append_input(snapshot)`; paste remaps inputs between pasted steps and appends.
- Schema twins completed (JSON schema is source of truth); stale "fifteen kinds" counts fixed.

## Structural changes forced by the 262144-byte source boundary
- Model crate was 265382 bytes. Fixed by: moving fault helpers to mut-steps, compacting the JSON twin (`model-events/gen_twins.py`), moving the three example texts into the examples crate (`examples/texts`), turning the binary retained-mounted-laws tests into an external `[[test]]` target.

## Findings
- DSL tokenizer treats `#` at token start as a comment: inputs like `x#0` MUST be quoted in `.dsl.semio` (`input="x#0"`). Unquoted inputs caused the timber example to load as the empty default scene (the reported regression). Assets and plate text are quoted; the demo chain is crosscut#0 -> lap-joint-cut#0 -> dowel-drill#0.
- `steps-flow-<hash>` handles depend on step order and edges; recomputed for 18 files (fixtures, two DSL assets, plate text); `reorder-steps` after-fixture needed new inputs and handle `steps-flow-b1827ee220884ff8`.
- Not mine: `concrete_forest_example_replays_every_step_on_the_kernel` fails with "prefix 0 detaches [...]" - replay logic belongs to the tree agent.
- Mutation rejection is an `Error`-level message with an empty diff; `apply_mutation` is policy-agnostic, so tests check `worst_level() >= Error`.

## Stock-input audit sites fixed
Model unit (`cursorInsertions`, `sample_step_on`), schema unit helpers, timeline-drop clone, viewer clipboard and copy-encoding law, sqlite Rust test and TS fixture (unique step ids, `root-stock` first, chained), `two-peer.json` + `two-peer.test.ts` (real step records), `mixed-capability-replay.json` (input kinds, asserted in the workshop contribution test).

## Tests
- `repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-process-process3d-mutations --no-fail-fast`: unit 126 passed, all per-kind targets passed (incl. change-step-input vectors).
- `bun test ✏️s/🔌️plugins/🏭️process/🧪️tests/👥️two-human/👥️two-peer.test.ts`: 4 passed.
- `repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-process-process3d-model -p semio-s-artifact-process-process3d-model-diff -p semio-s-artifact-process-process3d-io --no-fail-fast`: model unit 8 passed, binary retained-mounted-laws 5 passed, sqlite 13 passed, model-diff 3 passed, text snapshot 6 passed and 1 failed (`concrete_forest_example_replays_every_step_on_the_kernel`, prefix 0 detaches - replay logic, tree agent's area).
- Not run by me: inferences, editor crates (blocked earlier by other agents' compile errors in kit/editor).
- Temporary tooling (handle tool block, examples-crate tool target and dev-dependency) removed.
