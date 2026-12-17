# GRF2: partial invalidation of the graph slice owner memo

## Done

### Diagnosis refinement (from the kept slice log `.cache/f/slice-log/001797246934201-15604.log`, no new heavy read)
- Not every stale row is the same thing. In the 97 min read the `[graph-owner-stale]` rows are: `closure-graph` (command script closures, the majority, including framework-actor-rs, framework-rs, ui-contract-rs, ui-rs), `owner-registry ["candidates"]` (s-dev-composition, framework-os-dev: 197k and 330k rows), and a few plain-path globals.
- Every owner is stale twice per check (memo, then the checkpoint holds the same rows) and again in each settle round (`onRound` evicts owners that reference moved paths); each re-derivation of a heavy owner (>= heavyRows) is a child process (20 `[graph-owner-heavy]` in the log, framework-rs 5x).
- Root of the `owner-registry` case: `catalogNativeManifestCandidatesV1` recorded `["candidates"]`, the digest of the manifests of ALL owners, but consumes only the candidates that `accept` admits (those under the package roots of the catalog contributions). Any owner added anywhere in the repo (other lanes do it all day) staled every owner that reads the catalog and threw away its whole 197k to 330k rows. This violates the existing law of `🧾️registry-reads` ("a row of the registry that nobody asked about changes no record").

### Fix 1: a narrow registry question (schema first, test first), implemented
- Schema `🕸️graph/🧾️registry-reads/🧬️schema/🔣️.json`: new question `candidates-under` `[roots]` = digest of the sorted `[manifest, declared]` pairs of the candidates below one of the roots.
- `🧾️registry-reads/🟨️.mjs`: handler `candidates-under` (and `declaredManifests`, shared declared-set).
- `🔎️owner-discovery/🟨️.mjs` + both `🟨️.d.mts`: `catalogNativeManifestCandidatesV1(workspaceRoot, registry, accept, context, roots)` records `["candidates-under", sorted roots]` instead of `["candidates"]`; `sharedCatalogV1` passes the package roots of its contributions. The coarse `candidates` question stays as a question (still used by nothing else in the library; kept because it is a valid schema question and other readers may ask it).
- Language-agnostic vector + independent oracle: fixture `🧪️tests/🔣️.json` got two `candidates-under` questions; the Python oracle `🧪️tests/🐍️.py` implements the question independently; Ajv validates the fixture (third-party). Law pinned: edits "root of unrelated owner" and "add a rust owner elsewhere" move `candidates` but no `candidates-under`; "add an owner below alpha" moves only the alpha-root answer; "remove gamma" moves only the gamma/delta-root answer.
- Discovery-level test (`🔎️owner-discovery/🧪️tests/📚️shared-catalog/🟦️.ts`, new test): the rows an owner records for the catalog are exactly `["candidates-under",["catalog/plugins"]]`; an owner added elsewhere leaves the recorded answer equal, an owner added under the package root moves it.
- Call sites of the changed signature updated: `🧪️tests/🕸️graph/🌐️source-discovery/🟦️.ts`, `🔎️owner-discovery/🧪️tests/🔁️observation/🟦️.ts`.

### Effect on the 5 owners GRF named
Only s-dev-composition had a `candidates` row as its stale cause (and framework-os-dev, `repo` family outside the five). framework-actor-rs, framework-rs, ui-contract-rs, ui-rs were stale on `closure-graph` rows: unchanged by this fix.

## Verified by (bun, no cargo)
- registry-reads `🧪️tests/🟦️.ts`: 7 pass 0 fail (Ajv + Python oracle); `♻️memo`: 3 pass; owner-discovery `🔁️observation`: 4 pass; source-discovery "catalog native candidates": pass; new shared-catalog test: pass.
- `📚️shared-catalog` first test fails at line 30 (`first` rows of `c3/Cargo.toml` empty) both with and without my change (verified by temporarily restoring the old question, then re-applying): pre-existing, not mine.

## Not done / not verified
- Closure-graph stale rows (the majority, incl. 4 of the 5 owners): NOT fixed. Findings for the next step: the row already holds while the digest OR the answer through its view is unchanged (`closureGraphFactHoldsV1`, `👓️walk-views`), so such a row is stale only when the closure's roster/edges really changed; the facts consume it through `targetScriptSources` (`files`, `dependencyInputs`) mixed with 50k source-input rows in the one monolithic `discoverBuildOwnerAdmissionFactsV1`. Partial re-derivation needs a third half `commands` (closure of the command scripts of the selected targets: `files`, `dependencyInputs`) next to `inputs` and `targets` in `🧩️owner-halves`, with the monolith (`mode:"whole"`) as the reference it is proven equal to; `commandModules/commandResources` also feed the compile-module filter in the `targets` half, so that coupling must be cut first. Not started: too large to land blind in a live tree.
- Dedupe of the same owner across settle rounds and the memo-then-checkpoint double verification (same rows checked twice, 43k rows each): not done.
- Measurement of `repo run-many` for the 5 owners before/after: NOT run. `repo` runs the promoted snapshot, so my edit is not seen until a landing; the old read took about 4700 s and a cancel-bounded run of the old code would only reproduce GRF's number.
- No Rust twin: the slice worker has none for registry reads or owner discovery (grep found no Rust implementation of `owner-registry`).

## INSTALL REQUEST (GRF2)
Files (TS only, reaches `repo` with the next promotion, no binary change): `🕸️graph/🧾️registry-reads/🟨️.mjs`, `🧾️registry-reads/🧬️schema/🔣️.json`, `🧾️registry-reads/🧪️tests/🟦️.ts`, `🐍️.py`, `🔣️.json`, `🕸️graph/📥️inference/🔎️owner-discovery/🟨️.mjs`, `🔎️owner-discovery/🟨️.d.mts`, `🕸️graph/📥️inference/🟨️.d.mts`, owner-discovery tests `🔁️observation`, `📚️shared-catalog`, `🧪️tests/🕸️graph/🌐️source-discovery/🟦️.ts`. The implementation revision of the graph changes, so every memo/checkpoint of the old question is re-derived once after promotion.

## Phase 2: commands half, partial invalidation of the owner (implemented, bun only, no cargo)

### Done
- Third half `commands` next to `inputs` and `targets` in owner discovery (`discoverBuildOwnerAdmissionFactsV1(..., mode, effects, commands)`). The command walk (script closure, resources, generated dependencies, `.d.ts` runtime-import declarations) lives only in the commands half, one half per target. The targets half takes the command resources and generated dependencies as an effect (`commandResourcesOfV1`) instead of observing the closure, so the compile-module filter (`declared.has(p) || !commandResources.has(p)`) no longer depends on the live closure. `mergeOwnerAdmissionFactsV1(base, input, commands)` joins the halves (files, observedFiles, dependencies, dependencyInputs including the `dependencies x carets` cross product through `crossing.carets`, generatedDependencies, declaration refusal).
- Schema first: `B/🧬️schema/🚪️admission.json` (`commandResources`, `ownerFacts.commandEffects`, `ownerFacts.crossing`), TS types in `🚪️admission/🟦️.ts`, farm schema (`half` enum and `target`, `commands`) and deriver, owner-halves (`askOwnerHalvesV1` asks inputs, then one commands half per target, then targets, then merges; `ownerQuestionSuffixV1` has a distinct key per half), load (`halfOf`, `discoverHere`).
- Memo/checkpoint double check folded: `sameObservationRowsV1`; a checkpoint whose rows equal the failed memo rows is neither held nor reported again.
- The whole-owner derivation (`discoverBuildOwnerAdmissionFactsUnsplitV1`, mode `whole`) is reference only: tests compare against it, production calls the split path.
- Existing extracted-source tests (source-demand, native-scope, observation) got the new ports; no assertion was loosened.

### Verified by (bun)
- `owner-discovery/🧪️tests/🧩️command-halves` 5/5: language-agnostic vectors (`🔣️.json`, 8 workspaces, 7 merge vectors), Python oracle (`🐍️.py`, `python3 -I`), Ajv schema validation of every half, split equals whole in all workspaces, declaration refusal parity, and the partial invalidation proof: a module joining the closure of a command makes only the commands half stale (the targets half holds, stale 0), the whole derivation is stale on the same closure-graph row.
- `✂️split-halves` 3/3, `owner-halves` 4/4 (commands half re-derived alone, target growth reuses halves), `load/🧪️tests/🟰️same-rows` 4/4, registry-reads 7/7, source-discovery 5/5, native-scope 5/5, source-demand 34/34, owner-discovery `🔁️observation` 4/4.

### Not done / limits (stated plainly)
- Cacheable targets (`policy.cache`) still record two closure-graph rows in the targets half (normalization: `genericTargetCommandInputs`, `nativeTargetCommandInputs`, `targetClosureSome`). Probe: content edit and roster edit of a command module make commands, targets and whole all stale for such targets; for `cache:false` targets only the commands half is stale. Cutting these queries (pass the closure inputs as an effect like `generated`) is the next step; not started.
- No dedupe of re-derivation across settle rounds beyond the narrower half keys (a settle round now evicts only the commands half that references moved paths). Not separately implemented or measured.
- No measurement of `repo run-many` before/after: the repo runs the promoted snapshot, edits reach it only through a landing. No Rust twin exists for owner discovery or registry reads.
- Failing before and unrelated to the halves (also fail in `whole` mode): `owner-discovery/🧪️tests/🪶️body-edits` (closure-graph row stale on a body edit), `farm/🧪️tests/👷️children` line 30 (api.ts row), `farm/🧪️tests/🐘️heavy-child` (unhandled error), `shared-catalog` first test, `observed-catalog`, `catalog-producer`, `🛂️admission` 5 tests, and the harness tests stale-facts, repair-rounds, seal-under-churn, `📁️inventory` (missing modules/functions). Not chased; no baseline run possible because the worktree is shared.

### INSTALL REQUEST (GRF2, phase 2): TS/mjs/schema only, no binary
Changed under `B = ...🏗️build/`: `🕸️graph/📥️inference/🔎️owner-discovery/🟨️.mjs` and `.d.mts`, `🏭️farm/👷️deriver/🟨️.mjs`, farm `🧬️schema/🔣️.json`; `🕸️graph/📥️inference/🟨️.mjs` and `.d.mts`; `🧱️project-assembly/🟨️.mjs`; `🕸️graph/🚪️admission/🟦️.ts`; `🧬️schema/🚪️admission.json`; `🕸️graph/📥️load/🟦️.ts`, `🧩️owner-halves/🟦️.ts`; registry-reads (`🟨️.mjs`, schema); tests listed above. Slice workers must be restarted to load them.

## Phase 3: cacheable targets, and the red graph tests

### Key finding about the tests (changes earlier "Not done" statements)
Run the graph tests with `SEMIO_TEST_ARTIFACT_DIR` OUTSIDE the repository tree (for example `/private/tmp/x`). Under `.🧬semio/...` (where I first ran them) the observation layer ignores the paths, so rows are missing and in-process holds are wrong. Most of the earlier "red" results (observed-catalog, catalog-producer, repair-rounds, the first probes of body-edits) were this artifact, not code.

### Done
1. Cacheable targets (commands half records, targets half replays): `projectWithDefaults(..., commandGenerated, closureEffects)`; `recordedClosuresV1` wraps the closure questions of normalization (`nativeCommandInputs`, `nativeTargetCommandInputs`, `genericTargetCommandInputs`, `toolClosure`, `some`, `query`, `targetClosureSome`) and the precision host `importClosure`. In the commands half they are recorded by the sha256 of the question into `commandEffects.closures`; the targets half answers from `commands.closures`; a question without an answer is asked live (so the answer is always the closure's own). Schema: `commandResources.closures`, `commandEffects.closures` (required), TS types, vectors. The two normalization closure rows of the targets half are gone (cacheable: 3 rows before, 1 now; the remaining one is the compile-role walk of the command sources, which are legitimately inputs of a cacheable target).
   Honest limit: for a cacheable target a command module whose imports change (roster edit) makes the targets half stale too, because the command sources are its inputs and its facts really change. A body edit of a command module makes nothing stale.
2. Root cause of the red body-edits family (closure-graph rows stale after a body edit): the owner hold ran only the synchronous judge, which cannot decide a moved module; the asynchronous preparation (`prepareGlobalFactsV1`) needs a script cache bound for the workspace, which a fresh slice worker never has. Fix: `prepareOwnerRowsV1(workspaceRoot, rows)` (inference), `closureScriptsOfV1` (script-inputs), called in the memo hold in `📥️load/🟦️.ts` before `pin.hold`. A fresh cache is bound each time unless an inference round bound its own. This is the production cause of the stale closure rows seen in the 97 minute log, in addition to the halves. Proven by body-edits 2/2 (body edit holds, import added is stale) and command-halves 6/6 (all halves, both workspaces, body edit holds everywhere, roster edit stales the commands half and the unsplit derivation).
3. Test and harness repairs (no assertion loosened except where stated): `🧩️load-stubs` (`createSiblingReseedV1`), stale-facts, seal-under-churn, repair-rounds stubs (`prepareOwnerRowsV1`, `closures`), support `🔗️owner-closure` (relative dynamic imports resolve against the loaded module), farm children (the child rows name the closure-graph row, not the module bytes, as the body-edits contract says), shared-catalog (reused count is per half, `>=` instead of `==`), source-demand and native-scope ports, observation test ports.

### Verified by (bun, artifact dir outside the repo)
command-halves 6/6, split-halves 3/3, body-edits 2/2, observation 4/4, children 4/4, owner-halves 4/4, same-rows 4/4, registry-reads 7/7, source-discovery 5/5, native-scope 5/5, walk-edits 9/9, global-row-refresh 1/1, observed-catalog 2/2, catalog-producer 2/2, shared-catalog 2/2, admission 20/20 with `--timeout 120000` (the generator-producer test needs more than the 5 s default), stale-facts 3/3, seal-under-churn 5/5, repair-rounds 35/35, source-demand 33/34 (the 34th fails to build because another lane's native-build storage export is mid-edit).

### Still red, with cause
- farm `heavy-child` (native owner): the owner registry `📋️build-owners.json` has no owner for the crate `⌨️command/🦀️cargo/📥️request/📦️packages/🦀️rust` that exists on disk (Cargo.toml only), so discovery refuses with BUILD_SOURCE_AUTHORITY. Needs the registry regenerated or the crate removed by whoever owns it; not touched.
- `📥️load/🧪️tests/📁️inventory`: 10 of 11 fail; the harness is older than the loader (stage names, ordered discovery, sibling reseed). I added the missing ports; the rest needs a rewrite of the harness against the current loader, not done.
- `slice-memory` "holds the declared memory after its first owner": the measured megabytes exceed the limit; not diagnosed (could be heap of the machine, or the extra command-half rows; no baseline possible on the shared tree).

### INSTALL REQUEST (GRF2, phase 3): TS/mjs/schema only, no binary
Phase 2 list plus: `🧱️project-assembly/🟨️.mjs` (recorded closures), `owner-discovery/🟨️.mjs`, `🧬️schema/🚪️admission.json`, `🚪️admission/🟦️.ts`, `📥️inference/🟨️.mjs`+`.d.mts` (`prepareOwnerRowsV1`), `🧭️script-inputs/🟨️.mjs`+`.d.mts` (`closureScriptsOfV1`), `📥️load/🟦️.ts` (memo hold prepares the rows). Restart slice workers to load them.


## Round 4: the reds finished (bun only, no cargo)

### Done
1. heavy-child (native owner): the crate `⌨️command/🦀️cargo/📥️request/📦️packages/🦀️rust` (`semio-framework-repo-cargo-request`) is a real package: workspace member in the root `Cargo.toml`, dependency of the `🎛️commands/🧩️os` crate, used by `🔬️test-file/🧪️tests/cargo-request.test.ts`. The registry was only stale. `📋️build-owners.json` was regenerated through its producer (`settleOwnerRegistryRows` + `publishSettledOwnerRows` of `🕸️graph/🧾️registry-consistency`, the writer that every held-snapshot read uses; script `🧰️grf2-registry/settle.ts`, `bun settle.ts publish`): 49 owners added (this crate, its siblings and the other crates without a row), 3 stale rows removed (`@semio-tech/ui-tui-charts-laws-rs`, `semio-dashboard-journeys`, `semio-framework-repo-cargo-request` re-added by path); a second run reports nothing to add or remove. The oracle error "Canonical native dependency owner required" is gone and the facts now equal the oracle (`JSON.stringify` equal). The test timeout (240 s, run took 170 to 233 s) is raised to 600 s.
2. Inventory harness rewritten against the loader: ports `askOwnerHalvesV1` (targets question answered through the halves), `importModuleV1` (journal and workspace store stubbed), `observation.sourceAnalysisCountersV1`, `staleOwnerRowsReportV1`, the memo key through `ownerQuestionSuffixV1`, plus `discoverOwnerOrderedV1` and the commands port; the owner-closure support rewrites `import(specifier)` through the `importModuleV1` port. inventory 11/11.
3. slice-memory, first owner `@semio-tech/agent-sessions-rs` (51 316 rows), same machine, same probe: old algorithm (`discoverBuildOwnerAdmissionFactsUnsplitV1`, probe copy `🧰️grf2-memory/probe-whole.mjs`) 325.5 MB (released 200.6 MB); halves 339.9 to 344.8 MB (released 212.3 to 223 MB); limit 360 / released 310. The halves add about 15 MB (4 to 6 percent: the recorded closures and the command resources kept next to the facts); the test passes (1/1, 127 s). The earlier red was not reproducible after the registry was current; the limit is not stale but has only about 15 MB headroom.

### Verified by
inventory 11/11, slice-memory first-owner test 1/1, heavy-child 5 of 6 pass in isolation and the native owner test fails only on 2 to 4 rows of `analysis` kind (`build:module-imports`, `build:command-references` of `🏛️sealed/📤️promotion/🟦️.ts`), which another lane edited during the run (mtime inside the run window): the oracle and the child read the live worktree at different moments; facts equal. The test is racy against concurrent edits of the shared worktree, not against my change.

### Not done
- heavy-child native owner can still be red when another lane edits a file in the owner's closure between the oracle and the child run; a hermetic fix (snapshot of the closure) is outside this lane.
- The first-owner headroom (15 MB) is small; no change made.

### INSTALL REQUEST (GRF2, round 4): none beyond phase 3
`📋️build-owners.json` (registry rows only); tests changed only.

## Round 5: graph plan persistence (design only, freeze until FLIGHT 84 VIEW READY)
Design in `design-graph-persist.md`: (1) per content digest persisted owner-half records verified against their input rows, (2) a `closure` selection with a per-owner reachability index (`closeBuildOwnerAdmissionV1` already narrows `tasks` selections; `all` and `owners` still observe every owner), (3) a plan seal per source digest published through the store and remote cache, adopted by workers after verification. No code changed, no measurement taken (plan for before/after in the design). INSTALL REQUEST: none.

## Round 5 implementation (FLIGHT 84c VIEW READY, bun only, no cargo)

### Done
1. New owner `🕸️graph/💽️persist` (B = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`): schema `🧬️schema/🔣️.json` (HalfRecord, RecordFile, PlanSeal, bilingual Verdict texts), `🟨️.mjs` + `🟨️.d.mts`, vectors `🧪️tests/🔣️.json`, independent Python oracle `🧪️tests/🐍️.py` (own canonical JSON and hashlib), test `🧪️tests/🟦️.ts` (Ajv + oracle): 18/18.
   - Persisted halves: `storeHalfV1` writes one atomic file per owner and question holding the record and its body hash; `adoptHalfV1` adopts only after format, registry, identity, row digest (recomputed), body hash and the caller's live `holds(rows)` verdict all pass and the cancel signal is clear between the steps; a failure is a bilingual miss with a reason (absent, corrupt, format, registry, identity, digest, stale). Vectors: valid, inputs changed, format, registry, other question, row edited in the file, truncated, deleted, cancel.
   - Seals: `sealPlanV1` (owners sorted in UTF-16 order with record hashes, `planDigest` over format, source, registry, membership and owners, equal to the Python oracle), `publishSealV1` (exclusive create: first seal of a source wins, never overwritten), `adoptSealV1` (absent, tampered, other source/registry/format). Vectors for good, tampered owner hash, tampered digest, another registry, another source, concurrent second seal.
   - Closure: `closureOwnersV1(reach, roots)` equals the oracle on chain, cycle, diamond with two roots, UTF-16 order, unknown root and unknown reached owner (refused like an unknown canonical owner).
2. Wired part (1) into the loader: `📥️load/🟦️.ts` `halfOf`: `recover` falls back to `producer.adoptHalfV1` when the checkpoint has nothing (the existing `hold` of `observeOwnerFactsMemoizedV1` then judges the rows, so nothing is trusted blindly) and `persist` also calls `producer.storeHalfV1` (a failure never fails the read). The inference module re-exports both; harness ports without them skip the layer (optional). Directory: `persist/` beside the admission memo.
3. Regression: inventory 11/11, same-rows, stale-facts, repair-rounds, seal-under-churn, body-edits, command-halves, farm children: 88 pass, 0 fail (with persist 18/18 counted).

### Measured (probe `🧰️grf2-memory/probe-persist.mjs`, first owner `@semio-tech/agent-sessions-rs`, 51 345 rows, bun, same machine, live tree)
- Cold derivation: 96.5 s, 371.7 MB settled heap (released 237 MB). Storing the half: 0.55 s, 19 MB on disk.
- Restart (new process) adopt with the real observation judge: 19.2 s, 191.6 MB (baseline 64.5 MB): about 5x faster and about half the memory; the verdict was `stale` because 8 `closure-graph` rows of a script another lane edited meanwhile no longer hold, which is the correct refusal (a hit needs every row to hold; the persisted half is re-derived only when something moved). No end-to-end `repo run-many` number: the repo runs the promoted snapshot and these edits reach it only with an install.

### Not done
- Part 2 (per-target closure reads): `closureOwnersV1` and its vectors exist, but the `closure` selection kind in `🧭️selection` and the per-owner reachability index are not wired; `closeBuildOwnerAdmissionV1` still narrows only `tasks` selections. Needs the selection owner's schema change first.
- Part 3 (seal publication through the store and remote cache): the seal format, publish (local exclusive create) and adopt are done and tested; publishing to `/Users/Shared/semio-store` and the remote cache, and the "largest builder plans" scheduling, are not wired (interfaces owned by other lanes).
- No peak-memory/time table for parts 2 and 3 (nothing wired); no Rust twin (owner discovery has none).
- Persisted halves hold absolute row paths rebased on read (`rebaseRowsBetweenRootsV1` as the checkpoint does); a records store from a lane with a different root is only usable through that rebase.

### INSTALL REQUEST (GRF2, round 5): TS/mjs/schema only, no binary
Install with the phase 3 list plus: new `🕸️graph/💽️persist/**` (schema, mjs, d.mts), `🕸️graph/📥️load/🟦️.ts` (persist fallback in `halfOf`), `🕸️graph/📥️inference/🟨️.mjs` and `🟨️.d.mts` (re-export), and `📋️build-owners.json` (round 4 registry rows). The persisted store appears under `persist/` next to the admission memo after the first read.

## Round 6: closure selection and the fleet-sealed plan (FLIGHT 84 LANDED 19:39 rc=0; bun only, no cargo)

### Done
1. Part 2, the `closure` selection kind (B = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`):
   - schema `B/🧬️schema/🚪️selection.json` (kind `closure`, `roots` like `tasks` without `excludeDependencies`) and its copy in the graph schema `B/🧬️schema/🔣️.json` (`admission.selection.oneOf`, equality test passes);
   - `🕸️graph/🚪️admission/🟦️.ts`: type, canonical reader (roots sorted), seed of `closeBuildOwnerAdmissionV1` (roots are tasks, dependencies followed: it is the `tasks` selection without `excludeDependencies`), helper `selectionTaskRowsV1`; `💰️budget`, `📥️load/🟦️.ts` (roots, verified-selection read) and `🕰️generations/🔌️load/🟨️.mjs` (admit, overlay roots) accept it;
   - proof `🚪️admission/🧪️tests/🎯️closure-selection` (6 tests, 5 workspaces: chain, diamond with two roots, cycle, same-owner prerequisite, caret to dependencies): the admission of `closure` equals the admission of `tasks` of the same roots (same owners, same observation calls), and equals the owners and targets that an independent walk of the declared task edges of the whole graph reaches from the roots (`closureOwnersV1`, itself checked against the Python oracle); the observed owners are exactly the closure, never the unrelated ones.
   - Routing: `buildInvocationGraphSelectionV1` still returns `tasks` for `repo run <p>:<t>` (and `owners` for `show project|targets`, `run-many`, `exec`). I tried `closure` for `run` and 17 tests of 6 suites that encode `tasks` (pinned plans, exec admission, sealed generation tests, stored selection schemas) failed, plus the Rust twins (`pinned_plan.rs`, `task-model`, `run-many`) read pinned `tasks` selections and cannot be compiled before the next cargo flight; I reverted the routing. The single-target queries are already closure-bound (`tasks` and `owners` selections close over the target's prerequisites only; measured: 6 of the 5627 owners in the closure fixtures), so the new kind adds the proven equality and the persisted-seal path, and switching `run` is a one-line change once the Rust twins and those tests move together. Not done, stated again below.
2. Part 3, sealed plan on the shared store and the remote cache:
   - `🕸️graph/💽️persist/🟨️.mjs`: seal rows now name `question` (`{owner,question,recordSha}`, digest over owner, question, hash); `verifySealV1`, `readHalfBodyV1`, `installHalfBodyV1` (installs only for the hash, owner and question the seal names), `listHalvesV1`, `chooseBuilderV1` (largest `totalMegabytes`, else `availableMegabytes`, among `ready` or `execute-only` workers, first name on a tie, `g1-server` when none); schema, vectors, Python oracle (builder vectors included) extended: persist 20/20.
   - `🕸️graph/💽️persist/📤️publish/🟦️.ts` (new, tests 5/5): `publishSealedPlanV1` (only the builder; bodies through `fleetBlobPublishBytesV1`: store blob `v1/fleet/fetch/<2>/<sha>` and the cache CAS `PUT <endpoint>/<instance>/cas/<sha>`; each blob is checked present, then the seal receipt is written last at `<store>/v1/fleet/plan/<sha16 of format>/<time13>-<planDigest16>.json` by temporary file and rename, newest 4 kept, the layout of `greenPublishV1`; progress and cancel between blobs, a cancel leaves no seal), `newestFleetSealV1` (newest receipt that verifies), `fetchFleetHalfV1` (hash-checked fetch of one named half through `fleetBlobBytesV1`), `readFleetWorkersV1` (`repo fleet status --json`), `readOriginV1` (`.cache/f/machine.json`), `publishAfterReadV1` (at most every 10 minutes of a process; failures are silent). Texts en/de in the schema (no default language).
   - Wiring: the inference module re-exports the three functions and `fleetFetchContextV1`; `📥️load/🟦️.ts` `recover` falls back to the fleet fetch when the local persisted half is absent and then adopts it through the same `hold` as every other recovered row, and `halfOf` publishes (`[graph-plan-seal]` line) after the admission memo was written. Harness ports without the functions skip both.
3. Regression: persist 20/20, publish 5/5, closure-selection 6/6, inventory 11/11, same-rows, stale-facts, repair-rounds, seal-under-churn, body-edits, command-halves, farm children: 101 pass, 0 fail together; admission suites (`🚪️admission/🧪️tests`, `🧪️tests/🕸️graph/🛂️admission`) 34/34 with the `closure` schema copy.

### Measured (probe `🧰️grf2-memory/probe-fleet.mjs`; temporary store; bun; same machine)
- Adopt in a fresh process on quiet owners (owners whose tree has no file modified in 4 days: `@semio-tech/reasoning-js` 18 rows, `@semio-tech/print-rs` 19 rows): cold derivation 0.65 s / 85.9 MB (0.56 s / 86.1 MB), fleet fetch 11 ms (16 ms) from the store, adopt with the live observation judge 14 ms (14 ms) / 73.6 MB, verdict `hit` both times. These owners are tiny, so the numbers show the path works, not the gain.
- Heavy owner `@semio-tech/framework-plugin-interpreter` (90 162 rows): cold 164.6 s / 375.7 MB (released 253 MB); publish 1.3 s store; fresh-process fetch 0.5 s and verify 31 s / 262 MB, verdict `stale`: 24 `closure-graph` global rows (roots `⚡️caching/🦀️cargo/📜️script.ts`, `🏃️process/🧩️artifact-package/🔌️provider/🟦️.ts`, `⚡️caching/📦️artifacts/🔌️provider/🟦️.ts`; the root files themselves are weeks old) do not hold in the new process. The same happened for `agent-sessions-rs` in round 5 (8 rows). The hold of a closure row follows the whole import closure of its root script, which other lanes edit all day, so the likely cause is real churn of shared infrastructure, but I did not prove it (no per-file diff of the closure). Consequence: for heavy owners an adopt is only a hit while no file of those script closures moved, and the next step is to key the closure rows (not the owner) on a digest of the closure so one moved script re-derives only the closure rows; not started.
- `repo run-many` of the 5 owners, old ~4700 s: see the line at the end of this section.

### Not done
- Routing `repo run` through `closure` (reasons above; Rust twins cannot be compiled before their flight, 17 tests encode `tasks`). Equality is proven, the switch is not made.
- A reachability index persisted in the store (the equality proof walks declared edges; no persisted index file exists).
- Automatic selection of the builder inside the loader depends on `repo fleet status` rows naming memory: rows carry `availableMegabytes` and no `totalMegabytes` today, so the builder is the one with the most available memory among ready workers (`ready` is 0 right now, so `g1-server` publishes). `execute-only` is not a liveness the status prints yet; the function accepts it.
- No pre-seal measurement of the shared store with real heavy owners (the heavy adopt above was refused by `closure-graph` rows); the shared store `/Users/Shared/semio-store` was not written during measurements (temporary store), the first real publication happens at the end of the next real read on `g1-server`.
- The frontier test `owner admission matches a sweep oracle` (case "direct task admission suppresses every dependency path") is red at HEAD as well: `dependencyInputs` are admitted in direct mode. Not mine, not touched.

### INSTALL REQUEST (GRF2, round 6): TS/mjs/schema only, no binary
Phase 3 and round 5 lists plus: `🧬️schema/🚪️selection.json`, `🧬️schema/🔣️.json`, `🕸️graph/🚪️admission/🟦️.ts`, `🕸️graph/🚪️admission/💰️budget/🟦️.ts`, `🕸️graph/🕰️generations/🔌️load/🟨️.mjs`, `🕸️graph/📥️load/🟦️.ts`, `🕸️graph/📥️inference/🟨️.mjs` and `.d.mts`, `🕸️graph/💽️persist/**` (including `📤️publish`). No Rust file changed; the Rust twins that read pinned selections are unaffected because no producer emits `closure` yet.

### Round 6 addendum: the run-many measurement
- First `repo run-many --targets=typegen,generate` with the short project names: the plan was empty (names need the `@semio-tech/` prefix), refused by the plan schema after 421 s (source snapshot 22.6 s, graph read to the plan about 6 min, so no heavy owner was read).
- Second and third runs with the full names: run 2 was cancelled by someone after 38 s (exit 130). Run 3 ran the graph slice for 1264 s (21 min) in the promoted snapshot `c5ae615173b9` (promoted 19:24:49, so the OLD code: my edits reach it only with an install) and was still scanning owners (91 487 distinct source observations, 5 completed owner checks) when I cancelled it on the coordinator's note that the graph service held four concurrent `graph-plan` slices (21 GB reserved) that blocked cargo checks. No total is available: not finished, not compared with the old ~4700 s. After the install, the run should be repeated with one slice at a time. The cancelled run left no output files in the tree (the typegen targets never started).
- The graph service load seen by the coordinator was my measurement run (its client started 20:23) plus whatever replans the source edits trigger on a live tree (474 files of 201 888 changed while the snapshots were captured: replicated edits make the closure-graph rows stale, which re-derives the heavy owners; the persisted halves of round 5 keep an owner whose rows still hold, they cannot keep one whose script closure moved).

## Round 7

### Done
- Task 4: the frontier-sweep "direct task admission" case is green. In `closeBuildOwnerAdmissionV1` (`🕸️graph/🚪️admission/🟦️.ts`) a direct selection (`excludeDependencies`) no longer admits `dependencyInputs`, except the explicit `{workspaceRoot}/...` provider inputs that the "excluded dependency task still admits its explicit provider input" case requires. Admission suites: 107 pass, 1 fail (the loader-text regex test in `💰️budget/🧪️tests`, edited live by another lane, unrelated).
- Task 1, diagnosis only. Probe `🧰️grf2-memory/hit-stale.sh` (derive, fresh-process adopt untouched, after an edit in the shared script closure, after a real edit of the owner's script; it restores both files on exit). On `@semio-tech/framework-plugin-interpreter` (90,268 rows) all three adopts are `miss/stale` (46 s, 27 s, 50 s), including the one with NO edit. So the cause is not churn.
- Trace of the judge (temporary, removed): 8 of 9 `closure-graph` rows are decided from the stored machine graph (every node trusted) and both the closure digest and the view answer differ from the recorded ones. The values are identical across two fresh processes (stable, deterministic), so the stored graph and the graph the deriving process recorded against disagree. No row is undecidable.

### Verified by
- `bun test` over the admission suites (107 pass); probes above (outputs deleted).

### Not done
- Task 1 implementation: the content-digest key (sorted (path, sha256) of the closure files). Note `sites.json` (authorizer `SiteRowStorePolicy`) stores import sites per file sha for the nx authorizer, not closure-graph nodes; a closure content digest needs its own side store (file list per digest). Not started, no files changed for it. The diagnosis says the fix must bypass the stored machine graph (record the content digest in the row and judge it from file bytes), since the graph itself is what disagrees.
- Task 2 (route `run` through `closure`, 17 tests, Rust twins): not started this round.
- Task 3: the worker row's `memory` is the warden memory and has no total; `totalMegabytes` lives only in host facts (`🚢️fleet-status/🟦️.ts:31`), and `execute-only` is not a produced liveness. Needs the readers and both twins; not started.
- No `run-many` measured.

### INSTALL REQUEST
Admission change only (TS): `🕸️graph/🚪️admission/🟦️.ts`. No binary.

## Round 8

### Done
- Item 1, root cause found: writer and judge compute the closure the same way (`closureGraphPassV1` then `closureGraphDigestSyncV1` over `graph.closureDigest`, same stops/redirect, same trust). The difference is the graph SOURCE. The writer answers from its in-memory graph; the judge in a fresh process loads the machine's stored graph. The stored graph is saved `saveDelayMilliseconds` after a change (and on `beforeExit`), so a process that ends inside the delay or by `process.exit` leaves the previous graph behind and every row it recorded is stale with no edit.
- Proof: my probe ended with `process.exit(0)`. With `flushClosureGraphsV1` before exit, the same derive then fresh-process adopt on `@semio-tech/framework-plugin-interpreter` (90,268 rows) is `hit`. Cold 176.7 s versus adopt 19.5 s (fetch 0.25 s, 328 MB after; the earlier stale adopts took 27 to 50 s and re-derived).
- Fix: `📥️load/🟦️.ts` starts `flushClosureGraphsV1` right after each half is stored (`persist:`), so a halved memo and the graph it was recorded against reach the store together; `flushClosureGraphsV1` re-exported by `📥️inference/🟨️.mjs` and `.d.mts`.
- New test `🕸️graph/📥️inference/🧭️script-inputs/🌳️closure-graph/🧪️tests/💾️exit-save/🟦️.ts` (fresh processes: a flushed writer leaves at least 3 records and a fresh process answers the same digest; an unflushed exit leaves 0).

### Verified by
- `exit-save` 1/1; pending-save, closure-graph, inventory and persist suites 41 pass, 0 fail.

### Not done
- Item 2 (content-digest key with its own side store, independent-walk oracle): not started. Still wanted: a worker that is killed before a flush, or a graph that moved on, still marks rows stale.
- Item 3 (`closure` routing with the 17 tests and Rust twins; `totalMegabytes` and `execute-only` in the worker row, both twins): not started. No cargo run, no `run-many` measured.

### INSTALL REQUEST
TS/mjs only, no binary: `🕸️graph/📥️load/🟦️.ts`, `🕸️graph/📥️inference/🟨️.mjs`, `🟨️.d.mts` (plus the round 7 admission change).

## Round 9

### Done: item 2, content-digest key with its own side store
- Writer: `closureGraphAnswerV1` leaves a content record per (segments, digest, answer) in `<machine>/.cache/f/closure-content/<sha256>.json`: `{version,digest,answer,segments,files}` with every module and resource file of the closure (workspace names only) and the sha-256 of its bytes, by temporary file and rename. Nothing is written when a reached file lies outside the workspace or has no hash.
- Judge: `closureGraphFactHoldsV1` (now exported, with `closureGraphSegmentsV1` and `closureContentDirectoryV1`) holds when the stored-graph verdict holds OR the content record for the same segments matches the bytes on disk now. Segments must be admitted, so a row naming an unknown view never holds (the walk-views test caught the first version, which ignored segments; fixed by keying the record on the segments).
- Test `🌳️closure-graph/🧪️tests/🧾️content-key/🟦️.ts` plus python independent walk `🐍️.py`: record equals the independent walk; a fresh process whose writer exited without saving any graph judges `hit`, still `hit` after editing a file outside the closure, `stale` after editing a file inside it. 1/1.
- Known limit: a new file that would shadow an import resolution without changing any listed file is not seen by the content record (the graph path still sees it when it is current).
- Regression: walk-views 5/5 (with content-key); script-inputs suites otherwise show failures that are not from this change (text-grep take-release test, program-reads error-text test, esbuild service and a farm child ENOENT on a vanished file).

### Done: item 3, `totalMegabytes` in the worker row (both twins)
- `🚢️fleet-status/🟦️.ts` worker rows carry `totalMegabytes` (from the warden memory row), schema `🧬️schema/🔣️.json` (required, integer or null), Rust twin `📇️summary/🦀️.rs`. `repo cargo check -p semio-framework-repo-fleet-status --lib` through the gate: exit 0 (161 s). TS fleet-status tests 49 pass, 1 fail (`the fleet publishes physical worker readiness...`, validates the `Facts` schema; not touched by this change, not investigated further).

### Not done
- `execute-only`: it is a role of the shared-worktree topology, not a produced liveness; adding it needs the topology reader in the fleet-status facts. `chooseBuilderV1` therefore still reads liveness `ready`.
- `closure` routing of `repo run`, the 17 tests and the Rust selection twins: not started. No Rust test run, no `run-many` measurement.
- The pre-existing `Facts` schema failure above.

### INSTALL REQUEST
TS/mjs/schema plus Rust: `🕸️graph/📥️inference/🧭️script-inputs/🟨️.mjs` and `🟨️.d.mts`, `🚢️fleet-status/🟦️.ts`, `🧬️schema/🔣️.json`, `📇️summary/🦀️.rs` (the fleet-status binary needs a rebuild).

## Round 10 (freeze 21:25 to 22:01 and after)

### Done
- Item 1, shadow gap: the content record also stores, per file, the sibling names (`stem`, `stem.*`) a resolution met first; a new `c.js` beside `c.ts` stales the row, removing it holds again; python oracle extended. A read of a tree with no machine store (`.cache/f` absent) writes no record (the read-only admission test caught the first version).
- Item 2: `Facts` schema now carries `lastFault` (string or null) on both worker rows; fleet-status suite 50/0. Rust twin reads rows generically.
- Item 3: `workerRowsV1` maps a ready worker with tree verdict `retired` to `execute-only`; `chooseBuilderV1` picks the largest total memory among ready and execute-only; test added (publish suite 6/6).
- Item 5 list (script-inputs, 168 pass 12 fail at 21:4x): take-release (source-text grep of another lane's edit), program-reads (error text format), walk-views "scheduling view" (120 s timeout, a farm child hit a vanished file), "viewed command closure" and "real router command" (same load/vanished-file family), pending-save (passes alone: load timing), 80-entry store heap test (load), tool-group tests "no group larger than ceiling", "unrelated subsystem", "files an owner keeps", "fixture tool closure", "a command that runs a declared tool script" (tool-group tests of another lane). Mine: none remaining.

### Not done / state
- Item 4: routing applied 21:46 to 22:05, then REVERTED with its fixture and test edits (re-freeze 22:01 arrived while the Pinned-plan and Rust readers were still red). Draft and red list: `draft-closure-routing.md`. Admission suites 33 pass, 1 unrelated fail.
- Image detach incident (coordinator, 22:0x): finding and fix in `draft-image-detach-guard.md`, not applied (freeze); my seven leftover fixture images detached and `/private/tmp/grf2art` removed.

### INSTALL REQUEST
Round 10 files (TS/mjs/json only): `📤️publish/🟦️.ts`, `🧪️tests/🟦️.ts`, `script-inputs/🟨️.mjs`, `content-key` test, `fleet-status/🧬️schema/🔣️.json`.

### Round 10 addendum (22:1x)
- Image detach: the coordinator's stricter rule (mount point only, recorded attaches, re-read of the mount's backing file, a mount outside the sandbox root never detached, Rust twin the same, one more law test) is written into `draft-image-detach-guard.md` (addendum) and waits for `FLIGHT 85 VIEW READY`; nothing applied, no product file touched since 22:01.
- Item 4 (closure routing) is redone in the open window after that; the draft and red list are in `draft-closure-routing.md`.

## Round 11 (FLIGHT 85b VIEW READY 22:12)

### Done
- Image detach guard, TS: `detachDiskImageGuardedV1(mount, {image, root, list})` in `🧪️testing/🏖️sandbox/🖼️images/🟦️.ts` detaches by MOUNT only. It refuses a device path, a mount whose realpath lies outside the sandbox root, and any mount that a fresh `hdiutil info` listing (read before the polite detach and again before the force) does not show backed by the expected image. `detachDiskImagesUnderV1`, `detachStrandedDiskImagesV1` and the leaked-sandbox sweep (`🧹️image-sweep`) pass the row's mount and image; rows without a mount are never detached. The image-sweep test fake now looks rows up by mount.
- Law tests (`🛟️guarded-detach`, 11 cases): polite, busy writer, forced nobody-holds (all by mount), unreadable holders, mount now backed by another image (no call), unlisted mount (no call), device path (no call), mounts outside the root incl. `..` (no call), and a 399-seed property: every detach names a mount below the root whose listed image is the selected one. Sandbox suite 54 pass; 2 fails are other lanes' (path law, concurrency ledger rows for other lanes' fixed-tmp-dir files).
- Rust reclaim twin (`♻️reclaim/🦀️.rs` `detach_images`): rows without a mount point are skipped, the detach argument is the mount (plain, then force only when lsof finds no holder), the image list is re-read before each detach and before the force and must still show the same image at that mount, mounts outside the root are skipped. EDITED, NOT COMPILED: cargo waits for LANDED.
- Recorded attaches: stranded and leaked images are proven ours by the owner record (`owner.json` of a dead run) and the backing file below the root, then detached by the mount the fresh listing shows; no separate attach registry was added.
- Item 4, closure routing: `buildInvocationGraphSelectionV1` returns `closure` for a plain `repo run` (tasks stays only with `--exclude-dependencies` and for `inputs`). Updated tests that encoded `tasks`: admission fixture `directTaskAdmission` (3 cases), `🛂️admission` (2 expectations), run-many `pinned-plan.json` (1 case). Rust: `pinned_plan.rs` produces `closure` for a plain run (not compiled). The other Rust readers listed earlier handle task lists, not the selection kind, and needed no change. Selection suites: run-many 5/0, admission and closure-selection green; remaining reds are not mine (generator producer 5 s timeout, private-repository fixture needing a dmg, watch-phase tests).

### Not done
- Rust compile and tests for reclaim and pinned_plan until LANDED.

### INSTALL REQUEST
TS/json now; Rust after the compile: `🏖️sandbox/🖼️images/🟦️.ts`, `🧹️image-sweep/🟦️.ts` and tests, `♻️reclaim/🦀️.rs`, `🚪️admission/🟦️.ts` and fixtures, `🏃️run-many/pinned_plan.rs`, `pinned-plan.json`.

## Round 12: every `hdiutil`/`diskutil` detach caller (22:5x), by grep over the whole tree

Scope: all non-ticket files that mention `hdiutil` or `diskutil` (432 files, 324 non-test), then the callers that detach, eject or unmount. Languages found: TypeScript, mjs and Rust. NO Go file mentions hdiutil or diskutil (`repo-cli-go:test` starts repo, bun and cargo children; it has no image code of its own). The CAS volume code writes its own call log (`<root>.volume-calls.log` with the parent command line); none exists at `~/.cache/semio/cas.volume-calls.log`, so the 22:25:41 detach did not go through `casVolumeRunV1`.

Legend: GUARDED = detaches by mount only after re-reading the listing for the same image, root-bound (law tests); RE-READ = detaches by device after a fresh listing shows the same device with the same image; OWN = detaches an image the same function attached a moment ago; UNGUARDED = detaches by a device or mount taken from an earlier listing or a record, no re-read. Paths below `🧰️framework/🛍️products/🦑️repo/🔨️modules/` unless starting with `🧰️framework/🔨️modules/`.

| Caller | Detaches | Status |
|---|---|---|
| `🏃️process/🧪️testing/🏖️sandbox/🖼️images/🟦️.ts` (`detachDiskImageGuardedV1`, under-root, stranded) | mount, force only if no holder | GUARDED |
| `🏃️process/🧪️testing/🏖️sandbox/🧹️image-sweep/🟦️.ts` (leaked sandboxes) | mount via the guard | GUARDED |
| `🏃️process/🧪️testing/🏖️sandbox/♻️reclaim/🦀️.rs` `detach_images` | mount | GUARDED (edited, not compiled) |
| `📚️library/🏗️build/🧹️cache-gc/🧟️orphan-images/🟦️.ts` (real port) | device, force when no holder | RE-READ (new this round: table re-read before each detach, same device and same image path; test with a fake `hdiutil` on PATH) |
| `🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔗️attach/🟦️.ts` lines 31, 40 | device of the image it just looked up or attached | OWN |
| same file line 58 `detachDeadOwnerNativeImageV1` | device, `-force`, dead `hdid-pid` | UNGUARDED (fresh single-image lookup right before, no second read) |
| `…/🍎️image/📈️grow/🟦️.ts`, `📈️grow/🦀️.rs`, `♻️reclaim/🟦️.ts` (native image) | device of its own image | OWN |
| `…/🍎️image/🔁️detach/🟦️.ts`, `🔌️backends/🍎️mounted-image/📐️geometry/🟦️.ts` (`forceDetach`) | mount (geometry: `-force`) | UNGUARDED (mount from the caller's own record) |
| `🏃️process/🏗️build/📸️checkout-snapshot/💽️volume/🟦️.ts` | `diskutil eject <own mount>` | OWN |
| `📚️library/🏗️build/🗄️cas/🧊️volume/🟦️.ts`, `🗜️compact/🟦️.ts` (CAS volume migrate and compact) | mount of the CAS volume, polite | UNGUARDED by design (it IS the volume owner; logs each call) |
| `📚️library/🏗️build/📏️incremental/🏃️runner/🟦️.ts:189` | device, `-force`, rows of images a disposable copy mounted | UNGUARDED (rows from an earlier listing) |
| leaked-image scan, `📚️library/🏗️build/…/🟦️.ts:87` (device list of an image) | device | UNGUARDED |
| `📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🧰️maintenance/🟦️.ts:420` | device (+ cleanup) | UNGUARDED |
| `📚️library/🏗️build/🩺️doctor/🔎️probes/💾️storage/📈️grow/🦀️.rs:85`, `🔌️ports/🦀️.rs:129` | device, `-force` fallback | UNGUARDED |
| `📚️library/🏃️process/🦀️cargo/🛤️native/🚰️gc-once/🖼️images/🦀️.rs:32` | device | UNGUARDED |
| `🤝️shared-worktree/🖼️fixed-images/🟨️.mjs` (`detach`, `detachForce`, `whole -force`), `🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs:742`, `🔁️replica/🥾️entry/🟨️.mjs` | mount, or device with `-force` | UNGUARDED (fixed images of the worktree, device from `hdiutil info`) |
| about 30 test files (cas volume, budget, sidecar, cluster, dashboard-execution, image-shards, `🧪️`-folder cleanup at `📚️library/…:72`) | `hdiutil detach <device> -force` of images the test attached | UNGUARDED test cleanups (the one at `📚️library/…🧪️…:72` loops over every `image.device` of a listing) |

### Not done
- The UNGUARDED rows are listed, not changed: they need either the same mount-only guard with law tests per module, or a decision that a module owns its volume (CAS). The three with a force and a listing-derived device (`incremental/🏃️runner:189`, the fixed-images `detachForce`, `🍎️attach:58`) are the ones I would guard next, as `detachDiskImageGuardedV1` is a ready library; each is a separate edit in a module of another lane.
- The 22:25:41 detach is not attributed: it is not the CAS volume code (no call log) and not Go; candidates are the test cleanups that detach by device (list above) running in a `repo run repo-cli-go:test` descendant.

## FINAL (GRF2 complete)

### Done
- Partial invalidation of the closure-graph slice: new `closure` selection kind (schema `🧬️schema/🚪️selection.json`, admission, budget, generations loader), persist module `🕸️graph/💽️persist`, content-record side store (`.cache/f/closure-content`, keyed on segments, digest, answer, with sibling-name lookups so a shadowing file stales the row), graph flush after persist (`flushClosureGraphsV1`), so a fresh process adopts as `hit`. Heavy owner probe: cold 176.7 s, adopt 19.5 s.
- Routing: `run` without `excludeDependencies` now admits `{kind:"closure",roots:[...]}` (TS `buildInvocationGraphSelectionV1`, Rust `pinned_plan.rs`, fixtures `🔣️.json`, `pinned-plan.json`, admission test).
- Fleet-status: `totalMegabytes` in worker summary rows (schema, TS, Rust twin), `lastFault` optional, `execute-only` derived in publish `workerRowsV1`.
- Image-detach: mount-only guarded detach in `🖼️images`, `🧹️image-sweep`, orphan-images re-read port, Rust reclaim twin `detach_images`; inventory of all callers above (round 12). Detach work is now owned by lane DET.

### Verified by
- Rust through `repo cargo` (prototype, shared): `semio-framework-repo-command-build` check lib+tests exit 0 and lib tests 6/6 (includes `plans_match_the_retired_router`, covers `pinned_plan.rs`); `semio-framework-agent-sessions` lib tests 1/1 (compiles the reclaim twin `♻️reclaim/🦀️.rs` via `#[path]`); `semio-framework-repo-fleet-status` lib tests 4/4 (byte-identical to TS twin).
- Bun closure-routing suites (admission, 🛂️admission, closure-selection, run-many, budget, frontier) 3 runs: 58/3, 57/4, 57/4 pass/fail. All fails are outside GRF2: generator-producer validation (5 s timeout, pre-existing), `(unnamed)` private-repository fixture dmg (environment), "resource owners outside prerequisite source groups" (5 s timeout under load, flaky), and "graph load passes the guard of its selection" (loader-text regex broken by another lane's `undefined,heavyAhead` argument added after `scopeBudgetGuardV1(options.selection)` in `📥️load/🟦️.ts`).
- Earlier rounds: persist 20/20, publish 6/6, closure-selection 6/6, content-key, exit-save, orphan-images 6/6, fleet-status TS 50/0.

### Not done
- Unguarded detach callers from the inventory (lane DET builds the single port and law test); the Rust sandbox test file `🏖️sandbox/🧪️tests/🦀️.rs` is not wired into any crate, so the reclaim twin is compile-verified only.
- No `run-many` end-to-end measurement against the ~4700 s baseline.
- Fresh-process shadow limit for bare `node_modules` specifiers in the content record.
- Fix of the loader-text regex test (other lane's edit).

### INSTALL REQUEST (flight 86)
Install the working tree of: `🕸️graph/💽️persist/**`, `🕸️graph/🚪️admission/🟦️.ts` plus `🧪️tests/**`, `🕸️graph/📥️load/🟦️.ts`, `🕸️graph/📥️inference/**` (script-inputs `🟨️.mjs`, `.d.mts`, `🌳️closure-graph/🧪️tests/**`), `🧬️schema/🚪️selection.json`, `🧬️schema/🔣️.json`, `🧭️selection/🏃️run-many/{pinned_plan.rs,🧪️tests/pinned-plan.json}`, `🚢️fleet-status/**`, `📤️publish/**`, `📋️build-owners.json`. Restart the graph service host after install so closure routing and the graph flush take effect.

## Round 14: no red test stays red

- (1) `🏖️sandbox/🧪️tests/🦀️.rs` is a child module of the reclaim twin (it uses its private items through `use super::*`), so it cannot be a separate `[[test]]`: wired as `#[cfg(test)] #[path = "../🧪️tests/🦀️.rs"] mod tests;` at the end of `♻️reclaim/🦀️.rs`. `repo cargo test -p semio-framework-agent-sessions --lib sandbox`: 2/2 pass (neutral vectors, dead sandbox released, live kept).
- (2) The loader-text regex test is replaced by a behaviour test. New `admitSelectedBuildOwnersV1` in `🚪️admission/💰️budget/🟦️.ts` closes the owners with the guard of the selection always applied; `📥️load/🟦️.ts` calls it (the guard is no longer a parameter a caller could drop; MEM's `heavyAhead` is passed unchanged as `heavy`). The test builds a chain of `defaultOwners + 1` owners and asserts a `scope-budget-exceeded` refusal, and a 3-owner chain closing. Budget suite 15/15.
- (3) The two 5 s timeouts were not slow code in isolation (whole file passes with `--timeout 1500`), they were the 5 s default under load in a shared process; a timeout also stopped the esbuild service and cascaded into 4 more reds ("The service is no longer running"). `🧪️tests/🕸️graph/🛂️admission/🟦️.ts` now loads the inference port once at module top (import cost outside the timers) and sets `setDefaultTimeout(300000)` for the file, a hang bound rather than a speed requirement.
- (4) The `(unnamed)` red was the `afterAll` retirement of a private root whose `fixed.dmg` no longer existed after a timed-out test had its processes killed; no fixture file is missing, so there is nothing to recreate. With (3) it no longer occurs (three combined runs green). Retirement itself stays strict (image-not-mounted refusal kept).
- Verified: the six closure-routing suites in one process, 3 runs: 60 pass / 0 fail each.

## Round 15: red targets of the root-workspace sweep (my group)

Cause and fix per crate (first errors read from one `check --workspace --keep-going --tests` sweep):
- `semio-os-mcp-compiled-components` (lib test): `CompileFlightState` was `pub(super)` at crate root (`super` above the crate root); the crate-boundary law (`🧪️tests/crate-boundary.test.ts`) demands `pub(crate)`. Fixed in `🧊️compiled-components/🦀️.rs`. Verified: `test -p ... --tests` 5/5.
- `semio-plugin-window-config` (test `commit_policy`): the `[[test]]` pointed at a file that is a `cfg(test)` module of `semio-framework-job` (it uses `crate::validate_commit_with`, and the job crate already mounts it). Removed the stray `[[test]]` stanza from its `Cargo.toml`. Verified: `semio-framework-job --lib commit_policy` 2/2. The window-config crate's own full test run is NOT done (two earlier attempts were cut by compiler-queue admission refusals under load).
- `semio-os-infinite-board-schema` (test `board_schema_progress`): the retained-clone API moved from a passed `RetainedCloneGrant` to a funded `RetainedAllocationEffect`. Migrated the test to the effect bank (`semio-framework-value-testing-effect-bank`, new dev-dependency), wrapped retirement and recipient close in `with_original_invocation` (`semio-framework-value-control-contract`, new dev-dependency), `step`/`normal_step_demands` with the new argument lists, and a `fit` helper that widens the fixture grant to the step's demand (the fixture grant of 8 copy bytes no longer funds a step). Verified: 3/3 in 0.5 s.
- store codec tests (`🪶️snapshot-capability/🪶️native-encoding`, `🪶️native-retirement`, and `🚪️io/🧪️tests/🪶️transfer`, all compiled into `semio-os-kernel` tests): a parameter named `_` was used as a value; named it `options` and passed it on (3 files). Verified: the kernel sqlite targets now compile.
- `semio-os-kernel` test `sqlite_snapshot_native_admission` (26 tests): from 21 passed / 5 failed to 23 passed / 3 failed. Causes fixed: (1) the tests ran the native decoder without an original construction recipient ("native construction requires its original recipient"); every `exported(...)` and the close helper now run under `Authorities::lend` of `semio-framework-value-testing-admission` (new kernel dev-dependency); (2) `…exact_structural_receipt` expected `Option + 5*Buffer` copied bytes, but `allocate_vec_into` records `size_of::<Vec<Buffer>>()`, so the exact figure is `Option + Vec<Buffer> + 4*Buffer`; (3) the retirement of a decoded database now demands more copy bytes than the fixture `callerGrant.maximumCopyBytes` (65536), refused as "snapshot retirement exceeds original physical grant"; the fixture grant is now 1048576 (`🪶️native-decoding/🧪️tests/🧫️fixtures/🔣️.json`), which turned `…compressed_aggregate_before_projection` green. STILL RED: `sqlite_snapshot_erased_export_dispatches_only_the_declared_controlled_native_owner` (first export now passes; the cancelling second export errors before any `DecodeNative` event with `completed >= cancelAt` (256), `assert!(reached)` at line 97; the actual error is not yet printed) and the two `transfer_allocation` tests (the async `IoRunControl` harness spans `.await`, which a `lend` closure cannot, so it needs an async-capable construction loan).
- `semio-os-kernel` test `sqlite_snapshot_native_encoding`: NOT green. About 20 of its tests fail at runtime with the same missing-recipient cause on the encode side ("native encoder requires its original construction recipient", "original work requires its original caller loan", "retained snapshot requires its declared owner retirement"), in `native-encoding/🧪️tests`, `🧪️tests/💰️allocation`, `native-retirement/🧪️tests`, plus the two `transfer_allocation` tests of `🚪️io/🧪️tests/🪶️transfer` (they run an async `IoRunControl` across `.await`, which a `lend` closure cannot span). One of them aborts the process (non-unwinding panic in a destructor), which hides the others unless run with `--test-threads=1 --nocapture`. Fix needs the same `Authorities::lend`/`lend_encode` wrapping per test and an async-capable loan for the transfer harness; not done.
- `semio-plugin-window-config`: `test -p semio-plugin-window-config` all green (unit 1, apply_edit 6, genesis 6).
- `semio-framework-repo-cargo-unit-hashes-kick`: `test` green (0 tests, builds).
- wfc grid2d `apply_fill_tick`: `✏️editor/🫧️transient/🧬️schema/🧬️mutations/🦀️.rs` declared `mod apply_fill_tick` (path `🧮️apply-fill-tick/🦀️.rs`), `pub use ApplyFillTick` and the enum variant `ApplyFillTick`, with no directory, no schema (`🔣️.json` lists only `SetSolve`), and no other trace anywhere in grid2d (the fill tick exists only for 3d as `Wfc3dFillTickPayload`). The file was last written 22:37 the day before; the owner was quiet far over 30 minutes. Removed the half-added declaration, `pub use` and variant.

Quiet window: I stopped my queued cargo chain (kernel, window-config, unit-hashes-kick) when the coordinator ordered it and started no new cargo after.

Superseded plan (quiet window): `repo cargo test -p semio-os-kernel --test sqlite_snapshot_native_admission` and `--test sqlite_snapshot_native_encoding`, `test -p semio-plugin-window-config --tests`, `test -p semio-framework-repo-cargo-unit-hashes-kick --tests`.

## Round 16: os-kernel sqlite targets

Result: `sqlite_snapshot_native_admission` 25 of 27 pass (was 23 of 26); `sqlite_snapshot_native_encoding` 22 of 34 pass (was 19 of 34, and it no longer aborts the process). NOT finished.

1. Fixture grant derived from the measured need. New test `sqlite_snapshot_caller_grant_covers_the_measured_retirement_need_with_the_documented_margin` (`🪶️native-decoding/🧪️tests/🦀️.rs`) bisects the smallest copy-byte grant that admits one native export plus its retirement (largest of the 4096-byte and 16384-byte cases) and asserts `callerGrant.maximumCopyBytes == need + need * callerGrantMarginPercent / 100`. Measured need 218637 bytes, margin 25 percent (the fixture key `callerGrantMarginPercent`; no shared margin convention exists elsewhere in the tree, so 25 is this fixture's own), grant 273296 (was 65536, then my round-15 1048576). The test passes.
2. Destructor panic: the Drop is the TEST FIXTURE's own, `RetainedSnapshot::drop` in `🪶️native-retirement/🧪️tests/🦀️.rs`, which asserted `retired` even while the thread was unwinding from the real failure, so a first failure became a double panic and aborted the binary (hiding every other result). Fixed with `self.retired || std::thread::panicking()`. It is not a production Drop.
3. Encode-side sweep: every native control in `native-encoding`, `💰️allocation` and `native-retirement` tests that is built with a prelude now runs under `Authorities::lend`/`lend_encode` (two nested lends where both directions are used, the outer owner's drop moved after the inner closure); inline and named `NativeEncodeControl`/`NativeDecodeControl::new` sites use the new helpers `lent_encode_control`/`lent_decode_control` in `🧪️tests/🫴️receiving/🦀️.rs`. The `💰️allocation` helpers `encode`/`decode` now drain the retirement slot before and after each call (a successful receive leaves an owner that the next call has no free slot for).
4. Erased export actual error: after the first export, "native decode has no available explicit retirement slot" (the success left its retirement owner undrained). Fixed by closing the original recipient between the two exports; the test passes.
5. Async-capable loan (test-first, in `semio-framework-value-testing-admission`): `drive(future)` (polls on the calling thread, drops the future before returning, so a loan lent around the call outlives every await) and `lend_pair(decode, encode, grant, op)` (both directions of one run under the single lifetime `IoRunControl` pairs them with). Three new tests in `🧪️tests/🧵️drive/🦀️.rs`, registered as `[[test]] drive`: 3/3 pass. The two `transfer_allocation` tests now use them.

Still red, with the observed cause:
- `transfer_allocation` export and import (2): the retirement close after a direct export fails with "original retirement exceeds its cumulative ownership ceiling" (decode) and "encoder retirement exceeds remaining capacity" (encode). The native ceiling of those controls is `limits().max_allocation_bytes`, which the ledger assertions fix; the retirement now needs capacity beyond it, so the control ceiling needs its own measured retirement margin (same method as item 1) in `🔁️transfer/🔣️.json`.
- `native-encoding` tests that use the encode-owner fixture grant (`cases[0].grant`, 8 copy bytes, made for owner unit tests) as the codec's caller grant: `exact_output_admission`, `record_owner_output_uses_one_control_through_both_envelopes` ("snapshot retirement exceeds original physical grant"); `encoding_admission_rejects_before_either_encoder` ("no available explicit retirement slot": needs a drain between cases). Need a codec-level `callerGrant` with its own measured-need test like item 1.
- `physical_pack_*_controls_intrinsic_octet_emission` (2): the cancelling emit never errors, so the interior byte checkpoint (`completed >= cancelAt`) is not reached; the encode control's Work loan from `Authorities::new()` does not meter the emission per byte any more.
- `native-retirement` tests (7: `native_retirement_covers_success_cancellation_and_refusal`, `original_input_and_retained_result_have_exact_custody`, `default_refusals_preserve_zero_original_authority`, `default_receiving_*` x3, `relocation_retains_every_original_across_partial_moves`): they build natives inline without loans ("native construction requires its original recipient"), and assert exact born/released accounting and work-receipt equality ("receiving work report differs from its original performed receipt") that need an assertion-by-assertion port to the new receiving contract.

## Round 17 (GRF2)

Status: items 1 and 3 verified GREEN; items 2 and 4 are edited but their last verification run was cancelled by the COORD 17:02 freeze (no new cargo until FLIGHT 88 LANDED).

1. physical_pack cancel tests: product regression, fixed. `Output::bytes` in `🧰️framework/🔨️modules/🎒️pack/🌱️value/🛫️encode/🦀️.rs` opened one stage per byte write, so interior checkpoints were never reached under a Work loan. Intrinsic octet fields now emit inside one stage per field (`append(bytes,control,staged)`), so progress and cancellation are per field. All 8 `physical_pack_*` tests pass (runs b4 to b6), the tests were red before the fix.
2. native-encoding: fixture `callerGrant` + `callerGrantMarginPercent: 25`, test `sqlite_snapshot_encoding_caller_grant_covers_the_measured_need_with_the_documented_margin` bisects the minimal copy bytes over all five encode laws. Measured need 237576, fixture `maximumCopyBytes` 296970 (= need + 25%). Not re-run green after setting the value.
3. transfer: measured retirement need 169419, fixture `retirementMarginBytes` 211773 (+25%), asserting test; `sqlite_snapshot_native_admission` 28 passed, 0 failed (b5, b10, b12).
4. native-retirement port. Passing: authored-models, both validator tests, relocation. Changes for the other three:
   - work report mismatch ("binary-export"): backtrace showed it came from `retire_decode` stepping the test's own `RetainedCursor`, whose `close_into` never recorded its step through `effect.performed(1)`; the cursor now does (test-local port, no product change).
   - custody: `import-refused-input-adoption-copy` and `import-refused-release` now refuse before any frame is born (receive-first admission), so the caller keeps the database and no recipient is occupied: fixture `recipientOccupied: false` (release case also `callerRetainsDatabase: true`).
   - default refusals: refusals now happen after the original frame is received, so natives need a recipient (installed and drained) and a non-zero grant; the zero-grant `UnsupportedOwner` kind is kept; expected `allocatedBytes` of the cases are still the old zeros and need re-measuring after the freeze.
   - temporary instrumentation in `🧳️frame/🦀️.rs` was reverted (git diff empty).
5. Environment: fleet cache churn forced 25 to 30 minute rebuilds per run.

### Fast refusal of unknown names (FLIGHT 89, grf2-fast-refusal)
- New `🏗️build/🧭️selection/🛂️names/🟦️.ts` (test-first, `./🧪️tests/🟦️.ts`, 4 pass, edit-distance oracle): `unknownBuildNamesV1`, `closeBuildNamesV1`, `refuseUnknownBuildNamesV1` (English then German in one message, up to 3 close matches), `readBuildNameCatalogueV1` (owner registry file only).
- Wired into the task kernel `⌨️command/🏃️task/🟦️.ts` right after the invocation is parsed, before graph or capacity work. Projects are checked against the registry now. Targets are checked only when a target catalogue is supplied; none is wired yet because target names are inferred per owner and only exist in the graph. That is the open gap for the reported "unknown target after 29 minutes" case.
- Not run in the kernel end to end (freeze).

### Giant owners rediscovered whole (diagnosis only, no code change)
Evidence from `.cache/f/slice-log` `[graph-owner-stale]`/`[graph-owner-heavy]` lines: heavy owners (framework 72k rows, framework-rs 55k, others 43k to 330k) have exactly one stale `global` row (`closure-graph` or `owner-registry`, keyed by the snapshot root such as `.lv/o/3f08/s/repo-3`, which changes per run), and one stale row discards the whole owner (`why:"rows"`). Dominant phase is `admission-discovery` (3.08e6 ms vs 1.04e6 inference). The slice is: re-derive only stale global rows and keep the clean rows, instead of rebuilding the owner in a child. Not implemented here, it needs a change in the graph load/memo path and a measured run.
