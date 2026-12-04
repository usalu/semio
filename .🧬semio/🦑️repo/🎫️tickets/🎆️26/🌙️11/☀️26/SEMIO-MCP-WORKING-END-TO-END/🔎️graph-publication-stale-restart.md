# Graph publication no longer restarts a snapshot command

## Root cause
`publishGraphGeneration` (`.../⚡️caching/🕸️graph/📤️publication/🟦️.ts`) compared the command's input manifest with the LIVE tree (`retainManifestGateV1`, plus `SelectedPublicationSourceV1.verifyCurrent` right before commit) and threw `refuseBuildV1("stale","graph.publication-source-stale")` when `publish==="keep"`. The Nx failure tail turned that line into a stale-implementation error and the restart loop (`reexec`, exit 79) re-read the whole graph. With 50+ editors the live tree always moved.

## Why the check was unnecessary
The files go to the namespace `nxGraphNamespaceDirectoryV1(root,{toolingIdentity,workspaceRoot,graphIdentity=SEMIO_BUILD_GRAPH_DIGEST,implementationIdentity})`, and `lease.directory` is `NX_WORKSPACE_DATA_DIRECTORY` of this Nx run. The key is the digest of the graph pinned from the command's own snapshot. A command on a moved live tree reads another graph and gets another digest, hence another namespace. Reuse additionally needs a matching `NxGenerationClaimV1` receipt (`nxGenerationHoldsV1`). So the snapshot graph is current only for commands holding the same pin; nothing is made current for others and nothing needs withholding.

## Change
- `publication/🟦️.ts`: removed the manifest gate, `verifySource`/`verifyCurrent`, `manifestKeepV1`, the refusal and the selected-source wrapper; the generation is published directly under the lease.
- Deleted `publication/🎯️source/🟦️.ts` (only used for that check), its `bindPublicationSourceReadersV1` call in `🔏️authorizers/📦️runtime/🟦️.ts`, `📸️stale/🟦️.ts`, and the `selected*.json` fixtures plus their test.
- `🔧️tools/🧶️nx/🪵️failure-tail/🟦️.ts`: no longer recognizes `stale build.graph.publication-source-stale`.
- `🏗️build/📖️texts/🔣️.json`: removed `graph.publication-source-stale`.
- Tests: `🧪️tests/🟦️.ts` (moved live tree publishes cold and warm, no refusal, nothing kept, Ajv schema plus sqlite oracle), `🧪️tests/📸️stale.test.ts`, fixtures `stale.json`, `stale.schema.json`, `stale-manifest.json`.

## Results
`repo test-file` on `publication/🧪️tests/🟦️.ts`: 7 pass, 0 fail. On `📸️stale.test.ts`: 2 pass, 0 fail.

## Left over (consumer side, now never fed)
`🏗️build/📸️snapshot/🔄️fresh/🟨️.mjs`, its use in `🧷️format-stamps` (`🟨️.mjs`, `🔄️reexec`), `🧭️invocation/🗓️schedule`, `snapshotExitCode` 79 in the format-stamps schema, the `refusals.json` entry and `🔏️seal/🎯️selection` scope code (`selectedTaskScopeV1`). They are dead but wider than this ticket; remove them as a follow-up.

## Dead code removal

### Reachability proof
The message `Stale graph publication source manifest; restart required` and exit 79 (`snapshotExitCode`) were produced only in a closed loop. Grep over `🧰️framework`, `✏️s`, `.github` and `.devcontainer` (TS, MJS, Rust, JSON, YAML, patch) found these producers: the Nx failure tail (`stale build.graph.publication-source-stale`, removed with the refusal), `staleImplementationOfV1` mapping a child's exit 79 to that message, and `exitIfStaleImplementationV1` / `runWithStaleReexecV1` mapping that message to exit 79. Nothing raises 79 or the message from any other stale cause: implementation, half-edited module, concurrent edit, dependency readmission and source drift during a snapshot build all use `SEMIO_STALE_IMPLEMENTATION` codes with other messages and exit 75 (`exitCode`). `isFreshGraphRestartV1` matches only the one message by prefix. No Rust, shell, workflow or Nx patch code reads or emits 79.

### Removed
- `🏗️build/📸️snapshot/🔄️fresh/` (`🟨️.mjs`, `🟨️.d.mts`): `freshGraphRestartEnvironmentV1`, `isFreshGraphRestartV1`, `GRAPH_PUBLICATION_STALE_MESSAGE_V1`.
- `🏗️build/🧷️format-stamps/🟨️.mjs`: import, the exit-79 branch in `staleImplementationOfV1`, and the 79 choice in `exitIfStaleImplementationV1` (always `protocol.exitCode`).
- `🏗️build/🧷️format-stamps/🔄️reexec/🟨️.mjs`: import, the 79 yield code, and the replacement-environment rewrite (the restart now reuses `environment`).
- `🏗️build/🧭️invocation/🗓️schedule/🟦️.ts`: the `isFreshGraphRestartV1` condition in `runThroughBreaksV1`.
- `🏗️build/🧷️format-stamps/🧬️schema/🔣️.json` and `🟨️.d.mts`: `snapshotExitCode`.
- `🧰️framework/🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🧬️schema/🧾️refusals.json`: marker `GRAPH_PUBLICATION_STALE_MESSAGE_V1` and the message entry with its site.
- Tests and fixtures: `🔄️reexec/🧪️tests/📸️stale.test.ts` and `📸️stale.json` (all four tests exercised the removed 79 and fresh-restart path; the two fresh-capture tests duplicate `📸️snapshot/🧪️tests/🟦️.ts`, which keeps the required-fresh capture coverage).

### Kept
- `SEMIO_SOURCE_SNAPSHOT_FRESH` handling in `📸️snapshot/🟦️.ts`, the Rust plan (`🚏️plan/🚪️public/🦀️.rs`), `repo-cli/🦀️.rs` and the snapshot tests: it is an explicit environment switch and the `terminalRequest` path still requires a fresh capture; nothing sets it internally anymore, but it is a live user-settable input, so it is not dead by this change.
- `🔏️seal/🎯️selection/📥️scope` (`selectedTaskScopeV1`): not dead. `🎯️selection/🔌️sdk/🟦️.ts` calls it to build the selected graph scope, the authorizers runtime re-exports it, and the Nx patch lists it. It never depended on the publication source check; the earlier note was wrong.
- `📜️manifest` (`retainManifestGateV1` and friends): still used by the snapshot manifest tests and the publication test oracle.
- `publication/🧪️tests/📸️stale.test.ts` with `stale-manifest.json`: the regression that the Nx output no longer restarts the command.
- Exit 75 and all other restart paths, unchanged.
- `🗂️schema-document-index.json` (derived): untouched.

### Test results (`repo test-file`)
- `🔄️reexec/🧪️tests/🟦️.ts`: 1 pass, 0 fail.
- `🧾️refusals/🟦️.ts` (churn): 7 pass, 0 fail.
- `🪵️failure-tail/🧪️tests/🟦️.ts`: 11 pass, 0 fail.
- `📸️snapshot/🧪️tests/🟦️.ts`: 31 pass, 0 fail.
- `🧷️format-stamps/🧪️tests/🟦️.ts`: 17 pass, 0 fail.
- `🗓️schedule/🧪️tests/🎟️explicit-memory/🟦️.test.ts`: 1 pass, 0 fail.
No `repo run` build was started.
