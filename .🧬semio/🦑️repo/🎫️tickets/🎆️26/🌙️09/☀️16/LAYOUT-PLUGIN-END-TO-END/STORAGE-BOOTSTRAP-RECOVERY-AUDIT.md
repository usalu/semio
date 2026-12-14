# Storage Bootstrap Recovery Audit

At inspection `.cache/b/d`, `.cache/b/g`, and `.cache/b/p` were empty directories, with neither `fixed.dmg` nor image receipt. The root `node_modules` and repo package link point into missing dependency generation `82816453106c24a5663a`. No backing at the declared locations is available to attach; no retained matching image was established.

The native doctor probe `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/🔎️probes/🦀️.rs:184` classifies no backing as absent. The analysis at `🧮️analysis/🦀️.rs:206` emits backing-missing only when the image receipt is valid; the absence of both therefore does not trigger that finding. A healthy fix result cannot establish that dangling consumers were repaired.

The owned supported rebuild is `repo dependencies ensure` or `repo dependencies sync --all` (CLI help); the self-heal contract at `🏗️build/🏛️sealed/🧪️tests/🌱️self-heal/🟦️.ts:62` specifically requires the ensure front-door closure to import no installed package eagerly. The observed `@iarna/toml` 3261ead3 failure prevents the supported ensure route before recovery; a different working native zero-touch attachment or preserved matching image was not established by this scoped audit. `🏗️native/📜️script.ts` is native ecosystem synchronization, not proof of a separate JavaScript-store recovery entry. Do not infer success from the native doctor result.


## Source admission and stale launcher check

The current front-door eager closure contains 1,882 files and no installed eager imports (`20261213T110213235Z-20735-y05nyv`). Both actual Source captures succeed with `workspaceSources:true` in the detached-image state, verified by the new direct Node and SQLite regression `🏗️build/🏛️sealed/🧪️tests/🌱️self-heal/🟨️.mjs` (`20261213T110809556Z-24014-43rxzb`). That verifies capture, not execution or a repaired store.

A fresh normal `repo dependencies ensure` (`20261213T110652918Z-23274-l2olyg`) explicitly used the earlier promoted snapshot `afa4e7b7a785` and failed with 3261ead3. The captured execution owner and whether that snapshot contains a fixed live front door have not been established. Current graph input metadata parsing still calls `createRequire(...)("@iarna/toml")` at runtime; its connection to this failure has not been established. The safe next step is to identify the promoted generation and its failing importer before changing the parser, and qualify a normal owner-controlled promotion. No cache pointer, dependency link, or governor was changed.


## Promoted implementation ownership

The observed old door is `.🧬semio/🦑️repo/⚡️cache/implementation/f4f42a1b35aea802/afa4e7b7a785a6fa81946e0a16a682a95d2619ad52eee2a3f88018fa53120858.json`; its captured graph code retains runtime TOML requires. The current schema permits only `sealed` and `promote`. In `🏛️sealed/🚦️trampoline/🟦️.ts`, `promote` stages the door and every kernel, invokes the verified promotion owner, commits after verification, and returns without executing the supplied dependency command. Its implementation state is local under the ignored implementation cache. A no-fleet attempt would set `SEMIO_LANGUAGE=en SEMIO_FLEET_FETCH=off SEMIO_OFFLOAD=never SEMIO_REPO_SEAL=promote` on the native repo invocation, then run `repo dependencies ensure` separately only after a successful verified promotion. Promotion depends on its configured verification suites and its success with the store missing has not been demonstrated; no promotion or pointer change was performed here.

## Native launch and local tool promotion

Native 0021 used the regular playground command in local fallback. It reached `provisionRootDependenciesV1`, whose owned child ran the sealed `dependencies ensure` front door. The child stopped on the dangling dependency binding while resolving `@iarna/toml`; no source cut or application window was created by this attempt.

Direct `dependencies ensure` failed with the same error. The scoped doctor repair reported healthy while its underlying facts showed `loaderBlocked=true`, with three missing image files and receipts. The documented `SEMIO_REPO_SEAL=live` mode was rejected by the current tool, which accepts `sealed` and `promote`. The latter staged local snapshots and refused an unrelated dev-kernel capture on its missing `@semio-tech/process` workspace dependency. The tool reported that no pointer moved. These commands did not force replica re-admission.

The doctor source now reports a blocked loader when its dependency image and receipt are missing, with the healthy unused-partition and detached-image cases preserved. Five cases matched an independent SQLite model and Rust parsing passed. The managed Rust test was blocked before execution when a workspace generator could not resolve the missing `ajv` package. [Removal provenance](STORAGE-REMOVAL-PROVENANCE.md)


## Scoped candidate recovery

The live trampoline now selects recovery solely for the exact `dependencies ensure` command when the root dependency binding is missing or dangling and the call has no inherited partition pin. The recovery owner captures the door and dependency kernel into an isolated staged store using the authorizer workspace source index, admits a private exact candidate pin, and invokes the existing candidate-door launcher with the private partition root while preserving the original checkout as the workspace. It releases the pin before retiring its private store and never commits a shared implementation pointer. Other commands, healthy bindings and normal promotion retain their former routing.

Independent Node and SQLite selection, unrelated-kernel and custody laws passed `20261213T111752361Z-28997-wz5xbx`; the five edited TypeScript modules were parsed by Node and the runtime adapter imported without installed packages. The current root binding test passed `20261213T111736048Z-28880-b2yk73`. Real Bun compilation, candidate validation, child execution and dependency recovery have not yet been run.


The first private-path attempt staged both entries but the exact candidate pin refused a receipt without Source topology. The workspace Source capture now retains its own captured directory identities and observations directly, rather than borrowing an ordinary installed-dependency memo; the normal receipt then receives the actual topology. Node run `20261213T112311881Z-31302-9ybo8c` independently confirmed both real captures yield a nonempty `sealedTreeOfCaptureV1`. The next normal ensure (`20261213T112335447Z-31506-wdarw7`) crossed that pin and entered the actual dependency store stage; its final receipt remained pending at this observation.


`dependencies:workspace-edges:N` is cumulative across distinct scope/generation pairs and retry generations; `createJavascriptDependencyEdgeProgressV1` tracks per-pair maxima and adds their increments. The source walk discovers entries as it goes and publishes no planned total. Its capacity maximum is a refusal ceiling, not a denominator, so these records do not support a percentage or ETA.
