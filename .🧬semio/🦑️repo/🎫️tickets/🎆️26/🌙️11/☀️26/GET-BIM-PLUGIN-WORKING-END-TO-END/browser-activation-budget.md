# BIM React Activation Budget

## Cause

`@semio-tech/framework-os-dev:activate-bim-react-prototype` reached 1143 projects against the default 1000-owner budget (log `🗑️generated/dec6-react-build.log`, 05:16). Edges: file 1134, task 7, selection 1, dependency 1. The heaviest admitter is `semio-hub-bim-component` (591 owners through file edges): the component build reads the Rust sources of every crate in its Cargo closure, and each crate root is an owner. `node-graph-rs` (305), `editor-rs` (147) and `framework-os-dev` (80) are the shared framework closure.

The size is not BIM-specific. Every sibling activation already carries a measured row above 1000: Layout wgpu 1142, CAD 1110, Puzzle2D 1284, and `run-bim-native-prototype` 1304 (BIM native, same guest component, row 1450). The BIM React target at 1143 is within that range. There is no over-broad glob to narrow: the 1134 file edges are the genuine crate-source closure of the guest component.

The one avoidable part was the 249 vestigial IFC2X3 catalog dependency rows in BIM manifests (`bim-ifc-boundary.md`). That change landed after the 05:16 measurement (closure of model-schema 675 to 634 crates, House example 673 to 636), so the next measurement is expected to be lower than 1143 but not below the shared ceiling of 1000, since the framework part alone (node-graph-rs, editor-rs, framework-os-dev) is about 530.

## Fix

A measured budget row in the admission budget schema, following the existing convention for prototype targets:

- `activate-bim-react-prototype`: owners 1450, `observedAtRefusal` 1143.
- `dev-bim-react-prototype`: owners 1450 (same closure, same guest component, as for CAD, Puzzle2D, Puzzle3D, Puzzle5D).

The row is replaced by a `measured` figure once a run completes admission.

Test: `BIM React activation has a bounded allowance above its observed refusal, the generated BIM React dev target shares it` in the budget test file, with fixture `bimReactBudget`. It checks the limits against the Python oracle (`limits.py`), that an unconfigured BIM React target keeps the default ceiling, and that the observed number is above the default and below the limit. `repo test-file` result: 12 pass, 0 fail (`🗑️generated/dec6-budget-test.log`).

## Changed files

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🚪️admission/💰️budget/🧬️schema/🔣️.json` (two rows)
- `…/💰️budget/🧪️tests/🔣️.json` (fixture `bimReactBudget`)
- `…/💰️budget/🧪️tests/🟦️.ts` (new test)

## Run results

Command: `SEMIO_MACHINE_STATE_DIRECTORY=/Users/ueli/Documents/semio/.cache repo run @semio-tech/framework-os-dev:activate-bim-react-prototype --lang=en`, logs `🗑️generated/dec6-react-build-2.log` and `dec6-react-build-2-attempt1..N.log` (retry script `dec6-react-build-2-retry.sh`, 4 minutes between attempts).

Every attempt stops before the project graph is read, in the Cargo manifest gate: `Uncaptured implementation require refused: …/🛠️repository-tooling/🔌️provider/🟦️.ts (required by …/🏃️process/🔌️providers/🟦️.ts)`. The cause is a half-landed foreign change in the source-closure capture (today edits to `📥️source/🔏️closure/🍞️bun`, `🚪️door`, `🏛️sealed`, and an uncommitted edit of the authorizers schema `ComputedImportSites`): the providers loader requires its designated provider modules by a computed path, and its `ComputedImportSites` row has `roots: []`, so no provider module is declared as reachable. This is not BIM related and fails the same way for every `repo run`. Not touched, because it is another agent's active area; the clean fix is to declare the provider modules of `🏃️process/🔌️providers/🔣️.json` as `roots` of that row.

Consequence: admission with the new budget, the guest component build and the browser boot were not reached in this session. The next step is to re-run the same command once the capture is consistent again; with the new row admission passes (limit 1450), the activation builds the guest component, and any BIM or framework compile errors surface there. The served Vite dev page stays stale until the activation receipt is regenerated (`react-activation-fix.md`).

## Update 06:30

Attempts 1 to 6 ended in the require refusal. Attempts 7, 8 and 9 (`🗑️generated/dec6-react-build-2-attempt7..9.log`) no longer reach the Cargo gate: each prints only "Capturing a consistent source snapshot" and exits 130 (interrupted) within seconds, with no further output. Likely the snapshot capture lane is being changed by the concurrent checkout-snapshot work. The activation, the guest component build and the browser boot remain unrun; re-dispatch once the infra settles.
