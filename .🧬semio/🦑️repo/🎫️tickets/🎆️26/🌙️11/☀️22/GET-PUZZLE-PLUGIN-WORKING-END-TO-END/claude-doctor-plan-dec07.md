# repo doctor: "A host service plan is required"

## Root cause
- `doctor` is a native-only verb (catalogue: kernel `runtime`, requires `none`, nativeHandlers `doctor::try_run`; it is a graph-free verb in the selection schema). There is no TypeScript implementation.
- The installed launcher (`~/.local/share/semio/launcher/bin/versions/*/repo`, built 2026-11-29) predates the doctor module wiring in `repo-cli` (Cargo.toml dependency added 2026-12-04) and contains no doctor code. So the native stage declines and the door falls through to the TS runtime kernel (`bun ... door`).
- The runtime kernel (`⌨️command/⚙️runtime/🟦️.ts`) ends every non-handled verb in `runTaskGraphV1`, which calls `takePlannedGraphV1`. `invocationPlanRequestV1` (correctly) plans only `PLANNED_COMMANDS_V1`, so no plan handoff exists and the misleading error appears. Same for `repo doctor --bogus`, `--facts`, `--only=dependencies`.
- `repo capacity/leases/session/claim` work because the TS door has explicit pre-dispatch for them.

## Fix
- The command catalogue already declares doctor needs no plan; no catalogue change. Added a guard before `runTaskGraphV1`: a graph-free verb (`repositoryCommandReadsGraphV1` false) with no plan handoff and no reused graph is refused with the new bilingual text `native.required` ("served by the native repo binary; installed binary predates it; rebuild and reinstall the launcher").
- Files: `build/⌨️command/⚙️runtime/🟦️.ts`, `build/📖️texts/🔣️.json`, test `build/⌨️command/🧭️selection/🧪️tests/🟦️.ts`.
- Actually running `repo doctor` requires rebuilding/reinstalling the native launcher (cargo), which was out of bounds.
