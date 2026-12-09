# Nested partition pin (`pinAbsent`) from the workspace and script routes

## Root cause
- `pinAbsent` is raised in `executeImplementationOnceV1` (`🏗️build/🏛️sealed/📥️execution/🟦️.ts`), the one place that runs a verb kernel from the sealed snapshot. It demanded `SEMIO_SEALED_PARTITION_PIN` (or the restorable `SEMIO_SEALED_PARTITION_DIGEST`) from the environment.
- Only the sealed front door sets them: `🚦️trampoline` calls `acquirePartitionGroupV1` and puts pin, group digest and `SEMIO_SEALED_DOOR_DIGEST` into the env of the sealed door child.
- The workspace route (`bun 📜️script.ts dev mcp stdio os`) and the script route (`repo ./📜️script.ts`) never pass the trampoline, so the process holds no pin. No variable marks "nested": the failure is the absence of the pin variables. The root script's dependency gate (`provisionRootDependenciesV1`) starts the build script directly (`bun 🏗️build/📜️script.ts repo dependencies ensure`, a fresh birth that only filters the envelope variables), and the in-process `repo` route does the same; both reach the executor with nothing to inherit. Once the implementation became sealed-only (no `live` mode) the executor refused them.

## Fix
`🏗️build/🏛️sealed/📍️establish/🟦️.ts` (new): `resolvePartitionPinV1` decides the pin in order: inherited token while pinned, inherited digest restored (same group), and only when neither was inherited (no sealed front door started this process) the process pins the promoted group itself (`establishPartitionPinV1`: door plus every kernel, via `acquirePartitionGroupV1`, no promotion, no live tree). A token or digest that cannot be honoured is still refused (`pinLost` / `pinAbsent`), never replaced by a moving pointer. `pinnedCommandEnvironmentV1` hands the kernel the lease, group digest and door digest, so nested `repo` children adopt it like a front-door pin. `📥️execution/🟦️.ts` uses it.

## Tests
- Language-agnostic vectors: `🏗️build/🏛️sealed/📍️establish/🧪️tests/🔣️.json`; TS test `🟦️.ts` and an independent Python model `🐍️.py` (run from the TS test) agree on all 9 cases. 3 pass.
- Existing `🧪️tests/🔀️partition` and `🧪️tests/📏️closure` still pass (4 pass).

## Verification
- Probe (`mcp_call.py ... repo dev mcp stdio os ...`): initialize ok, `tools/list` answered, stderr `🗑️generated/pin-probe-err.txt` has zero `pinAbsent` / `did not start from a sealed` / `refresh failed` lines (staging was only waiting for memory capacity when the probe ended).
- Direct run of the build script with no pin (`bun 🏗️build/📜️script.ts repo dependencies ensure`), the exact provisioning shape: passes pin resolution and starts the kernel; it then ended with a host-warden memory cancellation of a `bun --eval` helper (capacity, unrelated to pins), twice.

## Notes
- Earlier the store could not promote (peer edit: `@semio-tech/ui-styling/builder/python/contract` undeclared for repo-lib); it promoted again later and the probe ran against the healthy store.
- A peer is mid-way through the sealed-only transition in the same files; edits here were minimal and additive.
