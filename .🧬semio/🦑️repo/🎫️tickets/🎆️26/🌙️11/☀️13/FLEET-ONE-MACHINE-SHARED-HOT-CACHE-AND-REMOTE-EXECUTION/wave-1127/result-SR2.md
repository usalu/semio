ready to land: /Users/ueli/semio-wave-sp/1203/SR2/stage (      74 files, id SR2b, after SR1d; rebased 3-way onto live after the B235238 stale refusal)

# SR2: every remaining "restart required" path pins by digest

Stacked on SR1 (SR1 stage is the base where files overlap). Rule applied: the process keeps the implementation or policy it loaded and uses it to the end; a newer on-disk version is taken at the next request or generation. Guards that re-hashed their own source or policy (requireCurrent*, staleImplementationV1 at load) were removed, not stubbed; no compat layer.

## Converted (all under 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library)
- Exact Source reader (🧮️digest/📥️read), data load (📋️data/📥️load): policy and implementation captured once at load.
- Rust descriptor read, publication, selection, receipt (⚡️caching/🦀️cargo/📦️units).
- Graph closure and session (🧾️closures), consumer (custody graphConsumerTextV1 replaces the pinned URL list), authority, storage mjs, inference bootstrap and invocation.
- Store and reservation (🏪️store), store tools caller, TypeScript re-export.
- Inventory reuse (👁️observation/📥️reuse, schema) and observation leftovers, cargo profile policy.
- Classifier row (🔁️churn refusals.json), fixtures (refusals, nx and bazel failure tails, settle-repeat, implementation-edit), README en/de.

## Retained on purpose (a real Source or format change, not a self-check)
- Build command loader entry check (requireCapturedBuildCommandV1) and its classifier text.
- Graph publication source-manifest staleness (workspace Source input; fresh snapshot).
- Observation "Stale source facts" (real Source changes), format-stamp moves, half-edited module loads.
- The pin predicate itself (implementationPinnedV1, SR1).

## Tests
- New 🏗️build/🧪️tests/🔒️loaded-guards: Python oracle counts every forbidden token (requireCurrent, restart required, Neustart, staleImplementationV1(, Stale loaded, implementationPinnedV1() in 22 converted files; TS agrees; all zero. 1/1 green.
- Concurrent-edit tests per family were rewritten by hand in the existing family tests (data load child process, descriptor batch/selection/publication "finishes on its loaded source and policy while a peer edits them", closure, store required, profile-recheck, reuse, presence, retention).
- Fixed along the way: profile-recheck oracle SQL (no short circuit on torn JSON), store-required revisionReaders row check, closure test restored helper and now evaluates the real authority initializer (was red on live too).
- Rebased onto live drift: reservation, store, storage phase test.

## Proof (overlay ~/.l/3f08/boot-SR2, nice 10, plain bun test per file; repo test-file unusable: live 🌎️hub/🗂️suites/🔣️.json is absent)
- Green: loaded-guards 1, profile-recheck 8, store required (reader revision), closure 2, storage phase 7, data 9, reuse 12, presence-batch 19, door 14, format-stamps 17, implementation-edit 10, loaded-image 17, captured-image 4, own-stamp 2.
- Typecheck: repo typecheck --local --no-importers on the 12 touched non-test .ts files: passed.
- Same result as live tree (baseline): admission 0/2, lifetime 0/1, shared-writer 0/4, scoped bridge 2/1, refusals 4/3 (native-build sites, as SR1 reported).

## Not proven
- Cargo descriptor read/publication/selection tests, storage main/scoped/nx-recovery, revision main test, presence and retention need the repo runner ("Original parent Script process invocation required") and could not run; rerun with repo test-file once the suites table is back. Retention physical test hung under plain bun (killed, recorded pid).


## SR2b rebase (12/04)
- SR1 files now live: dropped from the stage (revision mjs and schema, revision tests, captured-image, own-stamp, loaded-image, stale-reader delete).
- Class table: live table minus the 12 converted Stale loaded rows (incl. the orphan publication row of SR2a) and the SR1d row Cargo profile policy Source disappeared (its site was removed by the pinning); all SR1d rows kept.
- Fixture and test samples moved to the retained build command loader text; refusals ts keeps the live 60000 timeout. Bases re-recorded to live; storage mjs and observation mjs merged cleanly 3-way.
- Re-proof in one overlay with BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 (plain bun test): refusals 7/7 (red on the SR1d row before the fix), loaded-guards 1, profile-recheck 8, reuse 12, presence-batch 19, storage phase 7, closure 2, data 9, implementation-edit 10, format-stamps 17, door 13 of 14 and store-required 6 of 7 (the same 5 s timeouts as on the live tree under load 35 to 40), census 3.
- Typecheck was not re-run to completion (capacity wait over 13 min, host starved; killed my pid); the pre-rebase run passed on the same sources.
- GRAPH_PUBLICATION_STALE_MESSAGE_V1 does not exist in the live tree; nothing to merge.