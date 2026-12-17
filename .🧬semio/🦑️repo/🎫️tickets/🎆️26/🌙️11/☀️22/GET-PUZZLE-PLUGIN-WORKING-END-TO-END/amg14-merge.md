# amg14 merge of the 99 conflicting files

Method: three-way merge (git index blob as base, local, remote) per file with `amg14-res.py` hunk decisions, `amg14-wmerge.py` token merges and targeted edits. Decisions per file are in `🗑️generated/amg14-log.jsonl`. All `.conflict` helper files are removed.

Rule applied: the remote tree already holds an evolved version of most local features, so remote won and only local-only features were ported (envelope growth, inline-clone, shared_typed_root_projection, paged additions, census reuse, reinstall launcher choice, store-Ledger/store-Invalid texts, wasm failure tail, cancelled-unit learning was dropped with remote's cargo-grant).

## Must-survive verdicts
- Disk census reuse and reason codes (`💽️disk/physical.rs`, `🧹️disk-watermark` schema/ts/json, `censusReuseMilliseconds`): OK (merged).
- cache-status `📏️allocation`: present in `🧹️cache-gc/📋️status`, OK.
- nx single-flight denied: merged onto remote's "refused" model (claim 401/403/404/405 sets refused with cause). Test and fixture `🚫️denied` adapted. `repo test-file` of the nx single-flight tests exit 0: OK (merged).
- Dependencies owner relink (`♻️collection` relink and tests): present, OK.
- Graph custody Ledger error and store-Ledger/store-Invalid texts: OK (merged, runtime schema regenerated, sha matches).
- Admission reinstall launcher choice (`choose`/`on_path` + test): OK (merged).
- Build-memory: post-link factor 38 OK, ceiling osReserve 7372 / postLink 6900 OK (an external actor re-added the carving entries; untouched), policy.json generate 2400 OK, admission unknown-worker-class OK.
- `.cargo/config.toml` symbol-mangling-version=hashed: OK.
- Framework store fix (paged-one-item, edit owned_heap_bytes, publication edit_id): remote versions taken (remote already carries them); not re-verified by compile.

## Dropped or changed on purpose
- Local cold-ceiling / ColdRun design in the value tree dropped for remote's `retire_cold_run`; retirement crate `cargo check --all-targets` passes. Orphan fixture `🧊️cold-run.json` left.
- 013 budget module repaired by hand (exports `repositoryCacheBudgetV1`, `repositoryEnvelopeAcceptedV1`, `resolvedDeclarationV1`).
- 067 (maintenance .ts) was changed by someone else after the merge; left as is.

## Not done
- `cargo check` of store, replication, plugin, job crates and TS tests of the other touched modules were not run. `repo capacity status` starts; `repo capacity run` only waits for capacity (2 waiting).
- Last sealed-snapshot promotion errors (duplicate declarations of `ownershipWalkCheckpointedV1`, `remoteCacheRecycleDueV1`) were from earlier states; each now has one declaration.

## Follow-up verification
- `cargo check --all-targets` passed: store paged-one-item, replication mutation edit, plugin tool-run (wrapper exit 143 after "Finished", no errors), value, dsl, job with `--features testkit`. Job without `testkit` fails in test target `original-payload-builder` because its `[[test]]` lacks `required-features = ["testkit"]` (Cargo.toml dated Nov 29, not sync-caused).
- Orphan `🧊️cold-run.json` removed (no references).
- `repo test-file` exit 0: disk stuck-refusal, disk-watermark host-backoff/failure-backoff/collectable, dependencies relink and collection tests, admission post-link and unit-ceiling tests.
- `repo capacity run --memory=100 -- true` exit 0.
