# Adopted input law

The former driver test extracted an inputPorts variable removed before snapshot 55089add6256. The current driver enters withRepositoryCargoPassInputsV1 directly. The old test modeled a retired active-writer wrapper and refused foreign or resolution requests there; those are not the current pass owner contract. The retained current owner instead cold-captures when a matching view is unavailable and adopts only an exact selection under the same storage. Compiler workspace borrow has its own separate authority checks.

Migrated adopted-writer.test.ts and its neutral JSON cases to exercise the actual current pass function. The SQLite-backed cases check cold capture, exact nested reuse with before/after rechecks, and new capture for foreign storage or a changed manifest. The test verifies the driver names the same entry. Current stage custody plus migrated input tests pass 3 tests and 38 assertions, run 20261221T010658293Z-87796-v50kah. No production source changed.

Existing owner coverage was checked before migration. Independent compiler borrowing tests passed all six cases, including copied-owner refusal and narrowed-phase rechecks. The broader Cargo dependency run 20261221T010524836Z-84892-xupvu4 had 26 pass and 4 pre-existing failures: both adopted-only tests reference missing former functions, nested-pass source extraction lacks repositoryCargoManifestArgumentsV1, and a separate Wasm recovery test reports one attempt instead of two. Those separate suites were not suppressed or modified and are not represented as passing.


## Remaining four failures

Both adopted-only failures extract withAdoptedRepositoryCargoInputsV1 and withAdoptedRepositoryCargoPassInputsV1, neither present in current production. The current withRepositoryCargoInputsV1 and withRepositoryCargoPassInputsV1 select exact keys under the same retained storage and otherwise perform normal cold admission; the migrated actual-pass law covers that current selection. The failures alone do not prove a live ownership defect, although replacing the removed tests must preserve current foreign-storage, changed-selection and control-refinement checks.

The nested-pass failure is a definite extraction fixture defect: production dependencies/🟦️.ts:50 exports repositoryCargoManifestArgumentsV1 and the live pass function calls it at :140, but 🧪️tests/🟦️.ts:50 builds a Function scope without that binding. Bind the real function and its dependencies or exercise the exported owner directly, then retain the neutral selector and SQLite assertions.

The Wasm recovery test injects an old retry mock requiring options.retryable and old isWasmCompilerLaneFullV1/reportLaneFullV1 hooks. Current 🏃️process/🕸️wasm/🔣️policy/🟦️.ts:129–142 wraps the entire lane in retryAfterOutOfSpaceV1 without that optional predicate; the real helper defaults its predicate to true and classifies actual ENOSPC, so the first mock failure cannot establish production failure. The former lane-specific report/grow/capped classification is no longer called by that owner, and the scoped scan found no production call to reportLaneFullV1. Whether replacing it with generic collector recovery preserves intended distinct-image growth is not established. Preserve the safety obligation and test the current real typed ENOSPC retry after lane retirement, unknown/capped errors, cleanup failure and cancellation before retiring old law; separately investigate whether a full dedicated lane must report or grow. No production edit or heavy test was made.

## Current retained lane owner

The two obsolete adopted-only extraction tests referenced removed functions. Their cold capture and nested exact reuse are exercised by the migrated pass law. The unique retained-only refusal is now tested against withRepositoryCargoLaneSelectionV1 using the same neutral exact/other fixture: a matching held selection runs under its lane and receives three lane and configuration rechecks; the foreign manifest fails before body or rechecks. The nested pass harness now binds the actual exported repositoryCargoManifestArgumentsV1, retaining its original selector and nested/sibling assertions. No production files or fixture bytes changed.

Focused run 20261221T010935860Z-92142-86he3w: 22 pass, one fail, 335 assertions. The one unchanged failure is Wasm lane recovery: expected two attempts and one recovery for grows; observed one attempt and zero recoveries. It remains unsuppressed pending separate legacy lane-growth analysis.

## Wasm out-of-space recovery

The previous test asserted removed lane growth, cap and report callbacks and mocked retryable as mandatory. Current Wasm owner calls the generic retry owner without a retryable predicate. Its current retry contract defaults that predicate to true, authenticates ENOSPC/EDQUOT and uses the storage floor relief policy. There is no current lane-specific grow/capped/unknown branch in this owner.

The revised neutral fixture exercises the actual Wasm owner, the extracted current retry function and the real withEnospcReliefV1 policy, replacing only physical measurement and collection with controlled ports. A typed ENOSPC retires the lane before successful relief and a second compilation. Zero relief preserves the original error without a retry. Foreign errors and cancellation cause no relief; a cleanup failure propagates and causes no extra effect. SQLite independently selects expected attempts and relief counts. No production source changed and no actual collector ran.

Run 20261221T011135489Z-95299-y0qtra: the full affected dependency and retained-lane tests passed, 23 tests and 355 assertions.
