# 🔎️ Owned Workspace Check Under a Command Snapshot

Symptom: `repo test-file …/📸️snapshot/📜️manifest/🧪️tests/🟦️.ts` fails before any test with `Exact Original workspace required` (`requireOwnedWorkspaceV1` <- `readInactivePublicationDataV1`, resident service log `host-8a7b3c8c7929.log`, reference a6d49069, during `build:source-admission`).

## Root cause (hypothesis verified, with one correction)

The check `ownedWorkspaceOfV1(root, workspace, environment = process.env)` took the snapshot identity of the caller from the environment of the process that runs the check. The resident service (and its slice workers) is a shared process:

- Its Script envelope is issued by its own door at start. That door ran inside the command snapshot of whichever command started the service (`access-proof root=/Users/ueli/.l/3f08/s/repo-4`), so `callerRepositoryRootV1(capabilities)` is the **snapshot** root (the `repo-N` lane), `codeRoot` too.
- The requests carry the **original** checkout as `root` (`workerData.root`; stores, caches, publication). Cache opens therefore ask `requireOwnedWorkspaceV1(control, original)` with a caller root that is the snapshot: the original is neither the caller root nor below it, and `frozenOriginOfV1` found no receipt because `snapshotWorkerV1` strips `SEMIO_SOURCE_SNAPSHOT*` from the slice worker environment on purpose (and the service environment is the starter's, not the requester's).
- So it is the second variant of the hypothesis (caller root = snapshot, workspace = original), caused by the first (no snapshot variables in the service or worker environment). A path of the other direction (caller root original, workspace snapshot) is covered by the same capabilities (see below) and by the existing projection `withBuildGraphProjectSourceV1`.

Same defect, second site: `resetRepositoryCacheNamespaceV1` mapped the caller root with `frozenOriginOfV1(held)??held` (default `process.env`), and five more reset/regrow/relayout/dismantle/reclaim entry points used the caller root directly, so they addressed the mirror `.cache` of the snapshot.

## Fix: the identity travels in the issued capabilities

- `callerOriginalRootV1(capabilities)` (new, `⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts`): the original checkout the caller's repository root is a frozen snapshot of; the repository root itself for a live caller. Absolute path required.
- The issuer names it: `createNativeBuildCallerCapabilitiesV1` and `readBuildAuthoringCapabilitiesV1` (new optional `environment` argument, passed by `📤️child`) put `originalRoot` into the build caller capabilities from the verified receipt of **their own** environment (`frozenOriginOfV1(root, environment)`), only when the root is inside the snapshot of that receipt. Schemas: `🏗️build/🧬️schema/📥️caller.json`, `📥️invocation/🧬️schema/📥️workspace.json` (optional `originalRoot`), contract `NativeBuildCallerCapabilitiesV1`, `NativeOrchestrationCallerV1`, and the child projection `projectBuildOrchestrationCapabilitiesV1` keeps it.
- New small module `📥️invocation/🧊️frozen-origin/🟦️.ts`: `frozenOriginOfV1(candidate, environment)` (no default environment any more; only an issuer calls it) and `ownedWorkspaceOfV1({root, original}, workspace)` (pure function of the caller roots: below the original = itself, the caller's own snapshot root or below = the original, everything else refused).
- `♻️reset/🟦️.ts`: `requireOwnedWorkspaceV1` reads root and original from the issued control; `resetRepositoryCacheNamespaceV1` and the five regrow/relayout/dismantle/reclaim entry points use `callerOriginalRootV1`. `workspaceOfFrozenOriginV1`, `ownedRepositoryRootV1` and the default `process.env` readers are gone (no compatibility layer).

Grep over `🧰️framework`: the only consumers of `frozenOriginOfV1`, `ownedWorkspaceOfV1`, `workspaceOfFrozenOriginV1` were the reset module and its tests; all are updated. Other `SEMIO_SOURCE_SNAPSHOT*` readers (`📸️snapshot`, door main, typecheck, test-file, remote worker, sweep, compile-health) are command-process readers of their own environment and not callers of these functions.

## Tests

- New `📥️invocation/🧊️frozen-origin/🧪️tests/` (`🔣️.json`, independent Python oracle `🐍️.py` over path components, `🟦️.ts`): receipt vouching (11 rows), the law over caller roots (10 rows), capability shapes (5 rows).
- `📥️invocation/🧪️tests/🏠️caller-root/🟦️.ts`: an issued caller `{workspaceRoot: snapshot, originalRoot: original}` observes the original and below its own snapshot, refuses foreign, with no snapshot variables in the checking process.
- `♻️reset/⚡️recovery/🧪️tests/🟦️.ts` (frozen mirror rows, no environment any more) and `♻️reset/🧪️tests/🟦️.ts` (old environment test removed, moved to the fixture above).

## Results

See the end of this file (filled in after the runs).

### Test results (`repo test-file`, run in the background)

| file | result |
|---|---|
| `📥️invocation/🧊️frozen-origin/🧪️tests/🟦️.ts` (new) | passed, 3 pass, 0 fail |
| `📥️invocation/🧪️tests/🏠️caller-root/🟦️.ts` | passed, 4 pass, 0 fail |
| `♻️reset/⚡️recovery/🧪️tests/🟦️.ts` | passed, 7 pass, 0 fail |
| `♻️reset/🧪️tests/🟦️.ts` | passed, 13 pass, 0 fail |
| `🏗️build/📥️caller/🧪️tests/🧷️capabilities/🟦️.ts` | passed, 2 pass, 0 fail |
| `🏗️build/📥️caller/🧪️tests/🚪️door/🟦️.ts` | see final report |
| reproducer `🏗️build/📸️snapshot/📜️manifest/🧪️tests/🟦️.ts` | still running at report time (graph read after capacity waits, reached the project graph slice read without the refusal); not yet a verdict |

Notes: the first runs failed only because another agent's in-flight edit of `🔌️providers` broke the tool at load (`Closed script provider port declaration required`), and because of test-harness ports (the extracting harnesses had to receive `callerOriginalRootV1` and `ownedWorkspaceOfV1`). A refusal of `requireOwnedWorkspaceV1` through `observeInactivePublicationV1` surfaces as an unhandled rejection of the operation scope under bun, so refusals are asserted through the pure law and the extracted `requireOwnedWorkspaceV1`.

Logs: `🗑️generated/owned-ws-*.txt` (delete when done). Script: `owned-workspace-tests.sh`, `owned-workspace-tests-3.sh`.
