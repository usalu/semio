# GRF2 round 5: persist, narrow and seal the graph plan (design only)

Status: DESIGN ONLY. No product file was touched in this round. `coordination.md` has `FLIGHT 84 LANDED 19:08 rc=1 nothing flew` but no `FLIGHT 84 VIEW READY`, so the coordinator's freeze holds. Implementation starts when `FLIGHT 84 VIEW READY` appears. B = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`.

## What exists today (read in B/🕸️graph, so the design extends it rather than starting over)

| Piece | Where | What it already does | Gap |
|---|---|---|---|
| Admission memo | `📥️load/🧠️admission-memo` | closed admission of one scope plus every observation row and per-owner facts, stored on the machine, owners streamed (`readAdmissionMemoV1`), packed rows | keyed by scope, not by content digest; one stale row costs the whole scope; not published beyond the machine |
| Owner checkpoint | `📥️load/💾️owner-checkpoint` | pack files of owner facts per scope, flush with disk headroom check | per scope, per process lifetime rules, never shared |
| Owner vouch ledger | `📥️load/🪪️owner-vouch` | a restarted worker of the same read skips verified owners while the journal reports no change since the ledger cursor (also for a frozen snapshot lane) | needs an exact journal; lost after a journal epoch change or a service restart that loses the cursor |
| Facts pages | `📥️load/📚️owner-facts-pages` | resident-bounded owner facts | process-local scratch, deleted at exit by design |
| Plan pin | `📥️load/📌️plan-pin` | build-infrastructure rows keep their verdict for one plan | plan-local |
| Closure close | `🚪️admission/🟦️.ts` `closeBuildOwnerAdmissionV1` | for `tasks` selections closes over task prerequisites; an owner reached only through file edges is admitted ownership-only (never observed) | the selection kinds `all` and `owners` (used by whole-graph reads and many queries) still observe every owner |
| Sealed generations | `🏛️sealed`, `🔭️sealed-selection` | a bounded read of the newest sealed generation | a worker re-plans instead of adopting one when its source digest is not the sealed one |
| Halves (round 2 to 4) | `📥️inference/🔎️owner-discovery` | per owner `inputs`, `commands` (per target), `targets` halves with input digests (rows) per half | the halves are held only in the owner memo of one process or scope |

## 1. Persisted verified memo and inventory per content digest

Goal: a service restart (or a second worker on the same machine) reuses the verified owner memo and the inventory instead of re-deriving; 30-70 min becomes the cost of verifying digests.

Schema first (`🧬️schema/🕸️persist.json`, one new schema owned by `📥️load/💾️owner-checkpoint`, no code-first types):
- `OwnerHalfRecord`: `{owner, half: inputs|commands|targets, question (the existing ownerQuestionSuffixV1 key), facts, rowDigest, inputs: [{kind,path,digest}], format, registryDigest}`. `rowDigest` is the sha256 of the path rows (kind, path, fact) the half was observed through, exactly the id `📥️load/🪪️owner-vouch` already forms for an owner, now per half.
- `InventoryRecord`: `{scopeKey, membershipDigest, files: digest-of-sorted-list, directories}`.
- `Store layout`: content addressed, `<root>/graph-persist/<format>/<registryDigest>/<half-key>.<rowDigest>.pack`; one append-only index per format with an epoch; an entry is never rewritten, only superseded.

Verification, never trusting (this is the safety rule):
1. A record is adopted only if (a) `format` and `registryDigest` equal the live ones, (b) every `inputs` row still holds. `holds` is the existing `observationsHold` judge after `prepareOwnerRowsV1` (round 3), (c) its pack hash equals the index hash. Any failure is a miss and re-derives only that half.
2. Digests are content digests of the file bytes (size + mtime + inode are only a fast pre-filter, as in the analysis rows today), so a copy to another machine or a restored backup verifies the same.
3. The vouch ledger stays the fast path when a journal is exact; the persisted record is the slow-but-safe path when it is not (restart, epoch change).
4. A record for an owner whose `commands` half is stale re-derives that half only, because halves are separate records (round 2 to 4 invariants hold).

Progress and cancellation: the verify pass is an iteration with the existing `sliceReadStepV1("inventory")` progress and the invocation signal checked per record; the writer flushes through the existing checkpoint flush with its disk headroom refusal. Text en/de through the graph schema (`OwnerPersistReuse`, `OwnerPersistMiss`, `OwnerPersistRefused`), no default language.

Tests (test first): language-agnostic vectors `🧪️tests/🗃️persist-vectors/🔣️.json` (record present and valid, one input row edited, format changed, registry digest changed, pack truncated, index hash mismatch, record from another machine path, cancel mid verify); oracle `🐍️.py` (python3 -I) that recomputes `rowDigest` and the verdict from the vector files alone; reference oracle = a cold whole derivation; Ajv schema check. Equality: adopted facts `==` cold derivation facts for every vector.

Twins: owner discovery has no Rust twin (round 2 to 4 finding); the content-digest pack format is byte-specified in the schema so a Rust reader can be added later. No twin work now.

## 2. Plan per target closure

Goal: a single-target query reads only the owners of that target's closure.

Findings: `closeBuildOwnerAdmissionV1` already narrows a `tasks` selection to the target and its prerequisites; the cost is where the caller passes `all` or `owners` (query commands that only need one project's target, and the first inventory/registry passes), and where the closure itself needs facts the narrow selection does not have (file-edge owners are ownership-only, which is right).

Design:
- A new selection kind, `closure`: `{kind:"closure", roots:[{project,target}], through: ["task","file","declaration"]}`. The planner starts from the roots and asks, per owner, only the halves it needs: `inputs` + `commands` for a target it reaches, `targets` only for the targets reached. Owners reached through file edges stay ownership-only (never observed), as today.
- Per-owner declared reachability index (a small derived row per owner: names of owners it can reach by task/file/declaration edges, taken from the `targets` half). It is stored as a record of section 1, so a restart builds the closure of a target from the index instead of observing owners. Index records verify like any other record.
- The registry read stays whole (1074+ owners, cheap rows); only observation is narrowed.
- Soundness: the closure result must equal the whole-graph answer restricted to the closure. Oracle: whole-graph plan (the existing reference), restricted to the owners the closure names; vectors include a target with a long chain, a cycle, a file-edge only owner, an owner reached by two roots, and a missing owner (must fail the same way).

Progress/cancel: reuses the owner frontier trace (`ownerAdmissionFrontierV1`, `OwnerClosureTraceV1` already reports owners, passes and edge kinds); text en/de adds the owner count of the closure against the registry (`n of N owners`).

## 3. Seal a plan once per source digest and let workers adopt it

Goal: the largest builder plans once; 16 GB workers verify the seal and adopt instead of re-planning the 192k-file graph.

Schema first (`🧬️schema/🕸️plan-seal.json`):
- `PlanSeal`: `{format, sourceDigest, registryDigest, membershipDigest, selection, owners: [{name, recordDigest}], planDigest, builder: {host, ramBytes, started, finished}, signature?}`; `planDigest` = sha256 over the sorted owner record digests, so the seal is a Merkle-style summary over the records of section 1.
- Publication: the records and the seal go through the existing content store (`/Users/Shared/semio-store` on this fleet) and the remote cache (`🌐️remote-execution`), as content addressed blobs; the seal is the only mutable name (`plan/<format>/<sourceDigest>`), written by compare-and-swap so a worker never sees a half seal.

Adoption by a worker (verify, never trust):
1. Compute the worker's own `sourceDigest` (content digest of the planned source set, journal-independent) and `registryDigest`; a seal for another digest is ignored.
2. Fetch the seal, verify `planDigest` against the listed record digests, fetch records on demand (a single-target query fetches only the closure of section 2), and verify each record exactly as in section 1 (its input rows hold against this worker's checkout, hash equals).
3. A record that fails verification is re-derived locally (that half only); the worker never adopts an unverified record, so a stale or poisoned seal costs time, never correctness.
4. Memory: a worker holds records one owner at a time through the existing streamed owner reading and paged facts, so the slice read no longer needs the full-plan peak (2 to 7 GB today by worker report).

Builder side: the largest builder (most RAM) runs the plan once per source digest, seals, publishes; others skip planning. Cancellation: the publish step is cancellable and leaves no seal until every record is stored (seal last).

Tests: vectors for seal verify (good, tampered record, tampered planDigest, wrong source digest, wrong format, missing record, partial publication, concurrent builders racing the CAS); oracle recomputes `planDigest` in python and compares to the TS value; equality oracle = a cold local plan of the same source digest; Ajv. Text en/de.

## Measurement plan (before and after each of the three; numbers do not exist yet)

No measurement is claimed here. Harness, to be run after VIEW READY, bun only, artifact dir outside the repo, with a cancel bound on every run:
- Peak memory: `bun:jsc heapStats` plus process RSS sampled every second (the `🪶️slice-memory/🔭️owners` probe already does this per owner; extend it with a closure mode and a cold/warm/adopted mode).
- Time: wall time of `repo run-many` graph slice read for (a) the 5 owners GRF named, (b) one single-target query, (c) a service restart followed by the same read.
- Rows: before = today's code (`whole` reference path and the current halves), after = each step alone, then all three together. Report as a table in `result-grf2.md`.
- Known baselines from worker feedback, to be replaced by the measured ones: plan 30-70 min after a restart, 2-7 GB slice read.

## Order of work (after VIEW READY)
1. Schemas `persist.json`, `plan-seal.json` + vectors + python oracles (tests red first).
2. Section 1 (record store + verify + restart reuse), measured.
3. Section 2 (`closure` selection + reachability index), measured.
4. Section 3 (seal publish + adopt), measured.
5. Round 4 measurements remain valid: halves add about 15 MB on the first owner (slice-memory), limit 360 MB.

## Risks and open points
- Content digests of 192k files: the pre-filter (size, mtime, inode) must stay, else verification is as expensive as planning; the vouch ledger already uses it.
- The store and remote cache interface is owned by other lanes (`🌐️remote-execution`); the seal publishes through their public interface only, no direct store access.
- `closure` selection touches `selection` schema owned by `🧭️selection`; coordinate before editing.
- Native owners (cargo) read cargo metadata; their records must include the lock file digest as an input row, otherwise a seal could adopt stale native facts.
- Concurrent edits (other lanes) make the heavy-child oracle test racy (round 4); the vectors here use frozen temp workspaces to stay hermetic.

## INSTALL REQUEST (GRF2, round 5)
None. Design only; no product file changed. Implementation will list TS/mjs/schema files in `result-grf2.md` when it lands (no binary expected; Rust twin only if the sealed plan format is read by the Rust graph, to be decided).
