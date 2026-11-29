# Refused typed-command construction: close and typed refusal (2026-11-29)

Plain cargo `-j 2`, target `/Users/ueli/t/src-pt18` (deleted), one test per process (`pt18-*.sh` here; logs deleted). Paths relative to `🧰️framework/`.

## Root cause
1. No drain for an untaken failure. `OriginalConstructionAdmission` (`🔨️modules/🧵️job/🏭️construction/🦀️.rs`) keeps a refused construction's causes (`source`, `child`) until the owner calls `take_failure_into_step`. `close_step` returned `Ok(false)` forever while `failure_untaken()`, and `unbuilt()` (used by every owner's close) just calls `close_step`. Only owners with a failure field took the failure (op-binary, media-export, bytes ...). The typed source, and its nested qualification, admitting and producer owners, call `stepped`/`built`, which turn a `Failed` status into the generic "original construction failed; its complete causes remain in the admission" and then never take it. So `OriginalTypedCommandSource::pending()` stayed true and `Drop` asserted. Nobody was meant to drain it in those owners; the admission's own close was the only owner.
2. The typed refusal was dead code. `require_ui_safe_declaration` (the `interactive-job.not-ui-safe` backstop, "at the HEAD of admit_command_wire") was no longer called on the typed runtime path. The unproved verb therefore failed later, inside qualification (`command has no authentic registered application or framework producer`), as the generic construction failure.

## Fix
- `🔨️modules/🧵️job/🏭️construction/🦀️.rs`: `close_step` now discards an untaken failure itself (paid by the same metadata move and quote as `take_failure_into_step`: `take_failure_bytes`, `ORIGINAL_CONSTRUCTION_FAILURE_ITEMS`), then the existing slot-by-slot close reaches terminal. `close_demand` quotes that move and `close_items` returns 4 for it. Owners that take the failure first are unchanged. The drop of the data-only causes follows the `OriginalContiguousJobBytes` precedent.
- `🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📨️dispatch/📥️staging/🏃️runtime-command/🦀️.rs`: `prepare_runtime_typed_command` calls `self.tools.require_ui_safe_declaration(verb)?` right after the verb is known, before wire admission, so the typed `interactive-job.not-ui-safe` fault surfaces and no construction is started for a non-migrated verb.
- `🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/👷️jobs/📥️staging/🚪️ingress/🦀️.rs`: `require_ui_safe_declaration` `pub(crate)` -> `pub` (used across crates).
- New focused law `a_refused_construction_closes_without_its_failure_ever_being_taken` in `🔨️modules/🧵️job/🏭️construction/🧪️tests/🦀️.rs` (refused constructor, nobody takes the failure, close loop must reach `terminal_is_empty`).

## Results
| Run | Result |
|---|---|
| semio-framework-job `construction` unit tests (workspace `🧰️framework`) | 9 / 10; new law passes; `ready_never_escapes_an_unfinished_native_construction_receipt` fails on its clock-sweep `exercised > 0` assertion (its failed-admission branch is skipped and never reaches the changed code; not verified against the pre-change tree) |
| `activated_tool_factory_keys_are_an_exact_bijection_with_migrated_declarations` | pass (typed `interactive-job.not-ui-safe`, source closes) |
| semio-plugin-tests-11-2 | 42 / 42 |
| semio-plugin-tests-09-2 | 71 / 73, no new failures: same two peer-roster failures as before (`peer_presence_capture_...`, `peer_roster_saturation_...`) |

## Product changes reaching sourcing wasm
1. Framework `OriginalConstructionAdmission::close_step` / `close_demand` / `close_items` (all plugins using the admission close).
2. `prepare_runtime_typed_command` UI-safety check (runtime-originated typed commands; behavior change only for non-migrated verbs, which were refused anyway, now by name and early).
3. `require_ui_safe_declaration` visibility only.
Test-only: the new construction law.

## Open
- The previously noted `ready_never_escapes...` timing law needs a check against the pre-change tree by its owner.
- The qualification/admitting/producer owners still surface a generic construction refusal (by design they only need to close); typed refusals for other construction failures stay their callers' job.
