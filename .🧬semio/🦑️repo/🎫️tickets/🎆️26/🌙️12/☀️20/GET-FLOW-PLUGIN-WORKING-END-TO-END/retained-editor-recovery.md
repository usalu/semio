# Retained Flow recovery and editor findings

The funded `wV8yrAb` Flow guest linked successfully, but its two-copy stage admission refused the available space. The later repository-placement guest `wII2vxG` completed 1098 units, staged one component, and reported zero failures. A later repeat `wYEntXi` reused three local stages. Its subsequent BIM extension pass could not obtain the final 4096 MiB memory growth and retried. The owner was cancelled before a replacement lean-profile replay; no browser test passed in these runs.

The temporary repository placement was schema-first, bound to the issued original launch, and used the compiler owner's existing physical base-image branch. The separate published-Cargo pressure owner used non-waiting publication and pin leases, matching complete physical rosters and content digests before retirement; its tests included held reader/publisher races. The Cargo registry source owner used a shared-lock transient archive/roster proof and retained exact source custody. The scheduler owner checked exact captured source and environment identity before reusing a receipt; misses retained the original writer path. These previously verified edits are currently missing from some live shared files after replica drift; they must be reconciled with the active owner before another capture.

The first lean capture, `12b4f8…`, had an immutable checkout ledger mismatch: optional Cargo settlement had modified the staged Stdio Semio lock before offline refresh failed, leaving the ledger at the original hash. The current lock-settlement owner restores the original staged bytes atomically on settlement failure and refuses if restoration fails. A language-neutral fixture reproduces the partial write inside a real capture; Bun TOML and SQLite independently check the original package, and strict immutable checkout verification passes. The owner suite passed 14 tests and 62 assertions before replica drift and again after the exact repair was reapplied. The capture's previously corrupted directory was not edited.

The next capture, `b1bcc7…`, passed strict checkout admission but the descriptor prerequisite failed trying to refresh its read-only root Cargo lock. The standalone capture had `CARGO_HOME=null`, and its offline settlement could not locate `serde_json`; the registered owner later confirmed full locked offline metadata found the root lock stale. Pointing the capture at an existing compiler Cargo home without its storage reservation and registry lease would not authenticate that home. The current active launch instead uses the previously verified `64599…` cut with the current live component profile policy.

Retained-host freshness requires more than changing the boot-stage comparison. `♻️activation/🏃️execution/🟦️.ts:91` independently checks staged facts against `this.repoRoot`, and its activation artifact collection around line 109 reads source from global `repoRoot`; serve-start freshness and `♻️activation/🩺️readiness/🟦️.ts:153` also default to the live root. React contribution, session, catalog and loader selection are made from the live workspace. A coherent retained activation needs one issued checkout held and reverified across these boundaries and explicit source authority for component facts, activation freshness record and loader/host contracts. The existing prepared `sourceCut` has isolated product identity and is not automatically equivalent to the ordinary retained digest. No freshness comparison was weakened. At this audit the live playground file no longer exposed the retained digest wiring present in the running process, so the active snapshot and live source must be reconciled before any follow-on edit.

Confirmed exact rollback-repair paths:

- `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔒️lock-settle/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔒️lock-settle/🧪️tests/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔒️lock-settle/🧪️tests/failed-rewrite.json`

The current React activation now marks the Flow boot closure as required. Its SQLite-backed neutral fixture failed before the change and passes afterward; the actual closure owner against the generated catalog returns `flow` plus the nine BIM, brep, dictionary, draw, list, logic, math, primitive and text Flow extensions. The active producer predates this live correction. Exact changed files are `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🟦️.ts`, `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧪️tests/required-react.test.ts`, and `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧪️tests/required-react.json`.

After replica drift, the retained selector and stage wiring, repository placement, managed registry scope and exact transient proof, captured scheduler receipt fast path, and published pin owner were reconciled against the previous captured source while preserving peer changes. The neutral Flow selector and peer Shooting/WGPU source-cut schemas pass together (2 tests, 73 assertions); retained boot and placement laws pass; Cargo registry/fetched suites pass 28 tests and 217 assertions; scheduler/native-helper suites pass 17 tests and 93 assertions; and the pin owner suite passes 3 tests and 31 assertions. Flow prepared-cut support remains intentionally unexpanded: its separate browser evaluator package currently has no prepared-cut/source-bound publication, and its Vite delivery may select the global package.

Exact reconciled paths:

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧬️schema/🔣️.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/📨️playground-request/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧪️tests/flow-snapshot.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧱️stages/🧬️schema/🔣️.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧱️stages/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧱️stages/🏭️handlers/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📥️dependencies/🟢️ready/💾️storage/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📥️dependencies/🧾️fetched/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📥️dependencies/🧾️fetched/🧪️tests/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📥️dependencies/🧪️tests/🔒️fetch-order/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🧰️native-helpers/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/🧪️tests/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/📤️publication/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/📥️published/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts`

## Live placement and prepared Flow intake

The root request schema now admits repository compiler placement for ordinary Flow React prototype capture as well as a retained digest. It rejects source-cut, fresh lane, serve-existing, published emitter, other renderers, profiles, and variants. The neutral request fixture was first observed failing and then passed with SQLite and Ajv (1 test, 42 assertions).

The Vite input schema now has an explicit `preparedFlow` selection restricted to prototype React serve. An authenticated received Flow cut selects the canonical browser publication in that cut's products root; the existing strict artifact group retains the input before starting the listener. Once the prepared evaluator producer landed, the root schema admitted the Flow React prototype prepared cut and exact digest, while rejecting incompatible scopes and flags; request fixtures passed SQLite and Ajv (2 tests, 65 assertions).

Existing held-cut request, routing and actual child custody/cancellation regressions also passed (15 tests, 309 assertions).

Ordinary Flow React serve now requires its managed browser publication as well. The authored engine catalog classifies Flow as a distinct managed delivery, so the playground engine stage no longer looks for nonexistent generated files beside source. Vite preflight selects the existing Flow project `:wasm` target when the ordinary publication is missing; a held prepared cut does not fall back to that live producer. The producer/input and scope fixtures passed 9 tests and 67 assertions, including the independent Python producer oracle.

A real strict Vite listener initially returned 403 for the Flow alias outside the workspace. The selected Flow publication now shares the exact alias and filesystem-allow root; a focused real Vite test returns 200 for its core JS, Wasm, browser and host modules and 403 for an unrelated neighbor. A separate private-repository test passed 1 test and 6 assertions proving missing ordinary and cut-scoped Flow publications do not enter the held listener. A broader existing serve test has a stale literal assertion for `if(received)throw Error("Prepared cut activation receipt required")`; the forged-cut and engine-facet cases passed.

Play's normal and E2E listeners now request the same strict Flow product when the selected panes contain Flow. Its Vite allowlist includes the selected managed Flow and renderer-engine roots for those scopes. The neutral SQLite scope test passed 2 tests and 16 assertions; the actual generated catalog confirms `flow` and full selection require the product while `cad` does not. The real Play Vite config imports successfully. The `--exclude-dependencies` server expects the prior ordinary Flow activation to have published its input and will refuse absence.

The pinned Playwright CLI's dry list with the Flow locale filter found exactly the English and German Chromium cases. The Play config requires `PLAYWRIGHT_BASE_URL`, appends a trailing slash, and does not launch a server; use the actual origin from `Play ready` after direct Flow smoke passes. `PLAY_E2E_GPU=swiftshader` selects the validated headless graphics backend.

Additional paths:

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧪️tests/flow-snapshot.test.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧪️tests/flow-cut.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧪️tests/flow-cut.test.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/📇️catalog.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🧬️schema/🔣️.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🌐️allow/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🧪️tests/prepared-flow.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🧪️tests/prepared-flow.test.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🧪️tests/prepared-flow-missing.test.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🌐️serve/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🌐️serve/🏭️producers/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🌐️serve/🏭️producers/🧪️tests/🟦️.ts`
- `🏢️semio-tech/🎡️play/🔨️modules/🧩️runtime/📜️script.ts`
- `🏢️semio-tech/🎡️play/🔨️modules/🧩️runtime/🌊️flow/🟦️.ts`
- `🏢️semio-tech/🎡️play/🔨️modules/🧩️runtime/🌊️flow/🧪️tests/🔣️.json`
- `🏢️semio-tech/🎡️play/🔨️modules/🧩️runtime/🌊️flow/🧪️tests/🟦️.test.ts`
- `🏢️semio-tech/🎡️play/🏗️builder/🌐️vite/🟦️.ts`
