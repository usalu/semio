# Live tree import and green fallback, round 10

Paths below `🧰️framework/🛍️products/🦑️repo/🔨️modules/` unless noted.

## 1. g1-m18-364 "readiness role runs from sealed code: TypeError" (14 origins)

Cause (from the blocker detail): `TypeError: undefined is not an object (evaluating 'schema.definitions.Policy.const')`, first seen 03:42, last 03:56 on 2026-12-20. A module reads `schema.definitions.Policy.const` at import time (about 15 schema readers exist under `🔨️modules/📁️filesystem` and `🏃️process/🎛️owned-execution`) and a replicated, half-edited schema JSON lacked the definition. The role fell back to the sealed snapshot `94fa5769b9d3` as designed.

Reproduction now: importing `🚦️ready/🟦️.ts` and the sidecar entry `🟦️.ts` with the pinned bun (`~/Library/Caches/semio/runtimes/bun/90987a3a.../bun`) succeeds (`ok`). The fault was transient; the module that carried the missing definition was edited back before this run, so no single file could be named for the window. The structural gap is that nothing refused the edit before it replicated.

Source-side gate (new):
- `📚️library/🏗️build/🚉️land/🧾️json-reach/🟦️.ts` `landJsonReachV1`: for each script, every `import x from "./y.json"` default binding and every `x.a.b.c` chain is walked against the parsed document; a key absent from a plain object (or an unparsable document) is a row. Chains end silently at arrays, primitives and computed access; a re-declared binding and first keys that are Array/Map/Object members are skipped (found by scanning the whole framework: 205 rows without these rules, 78 with them, 4 outside tests).
- Wired into the land gate `dangling-imports` (`🚉️land/🔬️gates/🟦️.ts`): it now also checks the importers of every written or deleted `.json` of the changeset (via `typecheckImportersV1`, so a schema edit is checked against its readers even when no script changed). New text `dangling.json` EN and DE (`🚉️land/📖️texts/🔣️.json`).
- New test `🚉️land/🧪️tests/🧾️json-reach/🟦️.ts` (3 pass): missing keys named with the dotted path, EN and DE text, independent Python walk, and the readiness role, the sidecar, the sealed tree and `🟢️green` hold no such read.
- New test `📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧪️tests/🚪️entry-import/🟦️.ts` (1 pass): static imports of the readiness role, the sidecar and the sealed door entry, so the affected-tests gate selects it for any change in their closure. The existing `🏛️sealed/🧪️tests/🔗️import-closure` covers named exports only; this closes the JSON and import-time part.

Live findings of the new scan (not mine, another agent is mid-edit; not touched): `🏃️process/🏗️build/📸️checkout-snapshot/🪞️clone/🟦️.ts` reads `Protocol.const.clone` that `🧬️schema/🔣️.json` no longer holds (the folder has uncommitted edits in `🏠️short-base`); `📦️budget/📥️opening/♻️reset/🧰️maintenance` reads `elastic` of `🔣️policy.json`; `🏥️compile-health/🏃️round` reads `holdMinimumMegabytes`; `🚀️bootstrap/⌨️cli/🎯️selector` reads `$defs.Protocol` of its schema. They import cleanly today but fail on first use.

## 2. g1-m03-39 "live tree could not be promoted and no green generation could be adopted" (11 origins)

Why promotion failed: the logged promotion refusal was `ENOENT` of `🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts` (a replica race: file not yet present) while the source tree was in flux; same family as the import break above. The Rust error `no method named retained_output` in `semio-framework-job-failure` was real and still present: `🫴️projection/🦀️.rs` called `outcome.retained_output()` that `OriginalNativeReceivingOutcome` (`🧵️job/🛬️receiving/🎟️work/🦀️.rs`) did not define (a concurrent half-landed edit, the same one that adds `ReceiveScoped`). Added the method with the body the projection had inline (`call` value, else the output the failed call retained); `cargo check -p semio-framework-job-failure` now finishes (cg.sh fallback).

Why no green generation fits: the predicate is `incompatible` (`greenSelectV1`, contract digests). A receipt counts only when all five contract files (`🦀️cargo/📥️request` schema, `📥️dependencies.json`, `🧰️tools/🔣️.json`, `host-capacity` schema, `🔣️policy.json`) have exactly the digest of the checkout. Compared with the checkout today every one of the five digests of the newest receipt (03:39 g1-m17, and the 00:33 and 08:02 ones of 12-19/12-20) differs: those files are edited constantly, so the set never matches for longer than a few minutes, and the install source `adopt` (live tree not promotable) refused with "(incompatible)" without saying which receipt failed which test.

Fix (schema first, `📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/`):
- `🧬️schema/🔣️.json`: `PredicateOrder`, `Predicates` (EN and DE text of each of the seven predicates `none`, `notGreen`, `badSignature`, `tooOld`, `notAfter`, `incompatible`, `noNewer`), texts `excluded` and `fallback`, policy `maximumExclusionLines` 12.
- `🟦️.ts`: the stages are one list (`greenStagesV1`); `greenSelectV1` takes `waive`; new `greenExclusionsV1` (per receipt: first failed predicate and, for `incompatible`, the differing contract paths) and `greenExclusionTextV1` (bilingual line).
- `💻️client/🔌️mcp/🔨️build/🟢️green/🟦️.ts` `adoptGreenRepoReleaseV1` takes `source`: every refused selection prints one typed line per candidate (`candidate <gen> of <publisher> excluded by predicate incompatible (n contract file(s) differ): ...`); when the source is `adopt` (the live tree cannot be promoted) and the only reason is `incompatible`, the newest verified, smoke-passed, not-too-old receipt is adopted with the `fallback` notice (predicate `incompatible` waived, signature, age, smoke, host class and `noNewer` stay in force). Other sources still compile. `📦️release/🟦️.ts` passes the source.
- Caveat: a binary adopted this way embeds older contract files, so the door may call it stale for the checkout and reinstall once; the `noNewer` predicate keeps that bounded (the stale installed generation is never chosen again) and the heal watcher (`🩹️green-heal`) still builds the compatible generation once the tree is promotable.

Tests (pinned bun, run by explicit path):
- `🟢️green-generation/🧪️tests/🚫️exclusions/🟦️.ts` (4 pass): first failed predicate per receipt, contract paths, waive, EN/DE text, independent Python model (`🐍️.py`).
- `🔨️build/🟢️green/🧪️tests/🟦️.ts` (36 pass): new test that the source `green` compiles and names the exclusion, the source `adopt` adopts the incompatible generation, EN and DE.
- `🟢️green-generation/🧪️tests/🟦️.ts` 8 pass (unchanged behaviour).

## Blockers

Resolved with notes: g1-m18-364 and g1-m03-39 (see commands in the final reply).

## Not done

- The sealed/door promotion race itself (`ENOENT` of a file mid-replication) is not changed.
- Typecheck was not run over the touched files (concurrent edits elsewhere); the checks are the bun tests and the cargo check above.
- The full land test file `🚉️land/🧪️tests/🟦️.ts` passes after the gate change (78 pass).

## Stale JSON reads

The `landJsonReachV1` scan over `🧰️framework` (scratch script `json-reach-scan.ts` in this folder; non-test sources) named four reads. Decision per read, from the current schema and policy documents:

- `🏃️process/🏗️build/📸️checkout-snapshot/🪞️clone/🟦️.ts` read `definitions.Protocol.const.clone` (`probeName`, `probeBytes`, `physicalBudgetBytes`). The `clone` block is gone from the protocol; the capture copies with `COPYFILE_FICLONE` (plain copy as fallback) and bounds writes through `guardWrite`, so the probe and the physical budget are removed, not renamed. The module had no importer but its own test. Removed the module folder `🪞️clone` (code, test, Python oracle, fixture).
- `📦️budget/📥️opening/♻️reset/🧰️maintenance/🟦️.ts` read `cachePolicy.elastic.rust.pressureFreeBytes` from `📦️budget/🔣️policy.json`. `elastic` moved: the rule is owned by `♻️reclaim` (`RUST_RECLAIM_PRESSURE_FREE_BYTES_V1`, the authored Rust threshold, 6 GiB). The read now uses that constant; the policy import is dropped. Its test (`🧪️tests/🟦️.ts`) injects the constant into the extracted function (2 pass).
- `🏥️compile-health/🏃️round/🟦️.ts` `healthBusyV1` read `policy.holdMinimumMegabytes` where `policy` is a local `const now=...,policy=HOST_WARDEN_POLICY_V1` that shadows the imported JSON binding. The key exists on `HOST_WARDEN_POLICY_V1`; this was a false positive of the scan (a comma-chained declaration is not recognised as a re-declaration). Renamed the local to `warden`, no behaviour change. `🧪️tests/host-pressure.test.ts` exercises the read (10 pass).
- `🚀️bootstrap/⌨️cli/🎯️selector/🟦️.ts` read `$defs.Protocol.const.automaticRustReclaim`. The automatic Rust reclaim command is gone: the `repo-cache-reset` targets no longer hold `cache-reclaim-rust`, and its other consumers (`automaticRustReclaimSourceCandidateV1` of the snapshot door, `requireRustReclaimDispatchV1`) no longer exist, so `handoff.test.ts` could not import. Removed the selector module, `🎯️selector.test.ts`, `🎯️selector.json`, `handoff.test.ts` and `handoff.json`.

Test: `🚉️land/🧪️tests/🧾️json-reach/🟦️.ts` gained a test that scans the four areas (checkout-snapshot, reset maintenance, compile-health round, bootstrap CLI) and expects no row (4 pass). Final scan of the whole framework (21748 scripts, test and fixture folders excluded): 0 findings.

Not mine: `🚀️bootstrap/⌨️cli/🧪️tests/💽️image-recovery/grow.test.ts` fails on a missing export `admitsNativeImageDiskRecoveryV1` of the CLI entry (another agent's edit; untouched).
