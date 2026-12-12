# Result EGS (12/11): replica engine `every_scenario_reaches_the_expected_trees`

## Verdict
The test was stale, the code was right. `apply_class` + `Reverse(hlc)` (newest first inside a strict apply class, source before refs before `.git/objects`) is a deliberate, uncommitted feature of the replica (not DSG's `room`; `room` is always true in the scenarios): the TS twin `applyClassV1`/`applyOrderV1` (replica `🟦️.ts`), the vectors `🧫️fixtures/🏷️apply-class.json`, the Rust test `the_apply_class_of_every_vector_and_a_bounded_follow_takes_source_before_refs_and_notes` and the TS `🧪️tests/🏷️apply-class.ts` all say newest first. Only the oldest-first leftovers were stale, so the intended order stays and the leftovers were fixed.

## Done
- `⚙️engine/🧪️tests/🧫️fixtures/⏱️follow-budget.json`: scenario 1 renamed "applies the newest paths first" with trees f4,f5 -> f2..f5 -> all; scenario 2 (unpublished local edit) now follows `y.txt` (newer) first, `lost` empty, then `x.txt` with `lost: [x.txt]`.
- `⚙️engine/🧪️tests/🐍️.py` (independent Python oracle, replayed by `the_python_reference_model_agrees`): follow order is now `(apply_class, -version)` with its own `apply_class`, instead of oldest-first by version.
- `⚙️engine/🛬️follow/🦀️.rs`: `follow_within` docstring said "oldest first / manifest order"; now says apply class, newest first inside a class.

## Verified-by
- `repo cargo test -p semio-framework-replica-daemon -p semio-framework-replica-engine --no-fail-fast`: daemon 29/29 pass; engine 52/53 pass, the only failure is the known `a_corrupt_newest_checkpoint_resumes_from_the_previous_one...`. `every_scenario_reaches_the_expected_trees` and `the_python_reference_model_agrees` pass.
- TS (`repo test-file`): `🏷️apply-class.ts` 2/2, `🛑️apply-guard.ts` 2/2, `🌊️drain.ts` 3/3, `🧭️agree.ts` 4/4, `🧓️older-copy.ts` 2/2 pass. `⚖️clash/🧪️tests/🟦️.ts` ran > 9 min without finishing (not related to follow ordering; I stopped it); the full 114-file suite in one call stalled at file 5.

## Twin divergence closed (coordinator follow-up)
- Spec (`🏷️apply-class.json` description, `applyClassV1`/`apply_class` docstrings, `🏷️apply-class.ts` contract): "newest first inside a class", all four classes. Rust already did that; TS `applyOrderV1` sorted only classes 0/1. Fixed TS (`replica/🟦️.ts`: sort every class, docstring) => runtime code changed.
- Drift guard: `🏷️apply-class.json` gained `orders` (a mixed list of objects, refs, notes and manifests with expected apply sequence; class 2 and 3 distinguish the old TS behaviour). Consumed by TS (`🏷️apply-class.ts`, new test, 3/3), Rust (new `every_order_vector_is_applied_class_by_class_newest_first_inside_each_class` via new pub `follow::apply_key`, which `follow_within` now uses itself, so the test exercises the real key) and the Python oracle (`🐍️.py` checks `cases` and `orders`).
- A `.git/refs` scenario in `⏱️follow-budget.json` was tried and dropped: the scenario harness does not materialise plain-text refs, so it could not assert anything.

## Tie-break aligned (second follow-up)
- Contract everywhere: class, then milliseconds descending, then hlc counter descending, then path ascending; the origin never ranks (TS only holds an origin index, not comparable across machines).
- TS `applyOrderV1` takes the manifest `counter` column and sorts that way (call site passes `replica.manifest.counter`). Rust `follow::apply_key` now ranks by the `ms-counter` part of the hlc (origin stripped) instead of the whole string. Python oracle sorts `(class, -ms, -counter, path)`.
- Vector `orders[1]` in `🏷️apply-class.json` (equal ms, different counters, equal counter -> path); the Rust test gives every entry a different origin suffix so a regression to full-hlc ranking fails.

## Oracle "31/37": no disagreements
- The 6 are not disagreements: they are scenarios the fixture marks `unmodelled` with a stated reason, and the oracle skips them by design (flat-path model): file/directory clash, symlink indirection, line merge of an inbound edit, unread-backlog publish, base-aware delete, conflict ledger. Every modelled scenario (31) agrees, plus now the `cases` and `orders` vectors.
- Reaching 37/37 would mean building directory/link/line-merge/ledger semantics into the independent Python model, i.e. a second implementation of the merge engine; not done, as that would stop being a small independent oracle. Say so if you want it anyway (or the 6 un-marked and covered by Rust/TS-only scenarios, as they are today).

## Verified-by (rerun after the twin change)
- `repo cargo test -p semio-framework-replica-daemon -p semio-framework-replica-engine --no-fail-fast`: daemon 29/29; engine 53/54, only the known checkpoint test fails.
- TS `repo test-file`: apply-class 3/3, apply-guard 2/2, drain 3/3, agree 4/4, older-copy 2/2. `⚖️clash/🧪️tests/🟦️.ts` and the full 114-file suite stall under fleet load (not run to completion).
- `python3 -I 🐍️.py`: 31/37 scenarios agree, vectors and orders hold.

INSTALL REQUEST (EGS): native replica daemon + repo binary (engine `follow::apply_key`: ranking by ms+counter, origin ignored) and TS replica `applyOrderV1` (counter + path tie-break).
