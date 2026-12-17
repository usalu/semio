# Guest-IO Cargo API Port And Puzzle Test Dependency (Dec 10)

## Cause

`@semio-tech/puzzle-plugin:wasm:prototype` (a dependency task of `@semio-tech/puzzle-js:test`) crashed with `Export named 'runRepositoryCargoTestsV1' not found`. The importer is `🌎️hub/🧩️compositions/🧩️puzzle/🧪️tests/🧩️guest-io/🟦️.ts`. Admission (`🏃️process/🦀️cargo/🎟️admission/🟦️.ts`) now exports `runRepositoryCargoTests(packages,cwd,invocation,extraArgs,env)`, which prepares the Cargo workspace and runs `repo cargo test`. The native verb owns level, assertion budgets, policy, lane and capacity, so a caller no longer builds or passes `repositoryCargoTestPolicyV1`.

## Fix

- `guest-io/🟦️.ts` calls `runRepositoryCargoTests(["semio-hub-puzzle"],cwd,this.invocation,["--test","guest-io"],{...environment,SEMIO_TEST_ACTOR_COMPONENT,SEMIO_TEST_ACTOR_DESCRIPTOR,SEMIO_TEST_ACTOR_RECEIPT})` inside `withComponentModelV1`. Removed: manual preparation, `withRenewableIssuedResourceControlV1`, the policy object, the manifest constant and their imports. Kept: the contract/fixture check, the prototype-profile and catalog-row guards, and the check that the declared test-level budget covers the fixture's authored execution deadline.
- Import audit of every named relative import under `✏️s/🔌️plugins/🧩️puzzle`, `🌎️hub/🧩️compositions/🧩️puzzle`, `✏️s/🧑‍💻dev/🧩️puzzle` (298 files, script `gio-check-imports.ts`): the only missing export was `runRepositoryCargoTestsV1`. The other 11 reports are generated `.js` specifiers of `🤖️generated` files (resolved by build), not defects.

## Wasm dependency of puzzle-js:test

Not established. `puzzle-js` declares no `dependsOn`, `nx.json` has no `targetDefaults`, `package.json` has no workspace dependencies. A static import walk (`gio-closure.ts`) from `📜️script.ts` (199 files), the diff-parsers test (26) and the tool-job route test (99) reaches no file that mentions `puzzle-wasm`, `semio_puzzle` or a generated output. The edge is therefore made inside the graph engine's own inference (script/source demand, 1 `task` edge) and cannot be isolated without a sealed graph (none on this machine; `show_project` refuses under `current`). The 17 tasks are the closure of `puzzle-plugin:wasm`. Budget rows for puzzle-js were therefore kept.

## Results

Both reruns (`🗑️generated/gio-run-test.log`, `gio-run-audit.log`) no longer crash on the import; the Nx plan runs the 16 other tasks and fails at `@semio-tech/puzzle-plugin:wasm:prototype` with a new, different cause:

`breach process.source.boundary-exceeded {"crate":"semio-s-artifact-puzzle-2d-schema","files":24,"maxFiles":32,"bytes":269108,"maxBytes":262144}` (the per-file `read-bytes-exceeded 20283 > 13319` of `🔺️diff/🧳️retained/🏘️nodes/🦀️.rs` is the remaining-budget view of the same breach).

The crate `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema` exceeds its 256 KiB source budget by 6964 bytes. The files of the retained diff split (`🔺️diff/🦀️.rs` 38875, `🔺️diff/🧳️retained/**`, `🧱️records/🦀️.rs` 38839; edited Dec 10 03:23-04:23) belong to the half-landed 2d diff/records lane and were not touched. Fix: move at least 7 KB of that crate into a sibling crate (or split the largest file `🧬️mutations/🏷️literal-id-inverse/🦀️.rs`, 31778 bytes) by that lane. Both targets stay red until then.

## Touched files

- `🌎️hub/🧩️compositions/🧩️puzzle/🧪️tests/🧩️guest-io/🟦️.ts` (edited)
- Ticket scripts: `gio-check-imports.ts`, `gio-closure.ts`
