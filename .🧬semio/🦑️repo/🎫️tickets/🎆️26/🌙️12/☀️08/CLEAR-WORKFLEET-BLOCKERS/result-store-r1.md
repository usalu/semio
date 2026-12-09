# result-store-r1

STATUS: edits made against the current production API, NOT compile-verified.
Blocker: every `repo` command prints "The live tree has 256 change(s) that are not promoted ... running the sealed snapshot 7b23ed4a08d9 promoted at 03:49:42". `repo cargo check` therefore compiles the old snapshot, never these edits, and my run sat 30 min in the queue. `repo stage cargo` needs a `repo land checkout` stage. After promotion (`SEMIO_REPO_SEAL=promote`), run per crate:
`repo cargo --store=shared --configuration=prototype -- check --tests --keep-going -p <crate> --jobs 2`
No "before" re-check was possible; "before" = the ticket first-errors.

Common root cause: production API moved to effect-driven retirement (`close_step(body, effect)`, `retire_step(effect)`, `advance(id, effect)` returning poll or Result; `SharedUtf8::admit(.., &mut None)`). Tests still used grant-driven calls. Fix: drive through `semio_framework_value::testing::{fx, settled}` (testkit feature).

| crate | root cause | fix |
|---|---|---|
| store-document | `map(String::as_ptr)` | closure `\|text\|text.as_ptr()` in change-hydration test |
| store-engine-branch | `close_step(g)` | `fx(g, \|e\| owner.close_step(e))`; dev-dep testkit added |
| store-engine-stage | `retire_originals_step(grant)`, `SharedUtf8::admit` 2 args | fx wrapper, `&mut None` |
| store-initialization-runtime | `retire_step(g)` | fx wrapper |
| store-ephemeral | `close_step(grant).result` | `settled(fx(..))` x3 |
| store-message-ledger | same | settled(fx) x3; testkit dev-dep |
| store-one-item-publication | admit arity, `advance().unwrap()`, `box_close_step`, diagnostics stage advance/close | `&mut None`, `.result.unwrap()`, fx/settled |
| store-presence | closure arity, `step(grant)` | `observed_step(\|effect\|..)`, `close_original_effect_step` |
| store-retirement (paged), tests-10 backing | `close_step(g).result` | local `close_turn!` macro (closefix.py) |
| store-tests-01 | missing SNAPSHOT_READ_TURN_RESERVE | exported by testing prelude |
| store-tests-02 / document hydration tests | trait sigs (`close_step` body, `retire_owned` effect/reply, `retire_owned_demands`, `recover_retire_owned`), `.result` on Result | updated impls, `close_turn!`, removed `.result` |
| store-tests-06 | missing PersistedDocumentHydrationIdentity, RetainedWorkPoll/Outcome/Effect | prelude re-exports |
| store-tests-07 | `crate::original_close` unmounted; NativeDecodeWorkIssuer removed | mounted `🪙️close` module in bin-07; rewrote work-loan test with OriginalWorkAuthority::with_loan + WorkStock |
| store-tests-10 | RetainedTextMutation lacked OpBinaryReceiving | `original_decoded_operation_receiving!` in fixtures |

NOT done: durable-group-tests (fixtures close_step, CountedOp OpBinaryReceiving, group-outcome fixtures:217), member-open-tests (catalog:32/37, factory:227, dictionary), tests-03 (RetainedCloneEditCursor::last_turn_work removal, advance/close_step signatures), message-ledger other sites, remaining `close_step(..).result` sites listed by grep across the store tree (bin-06, bin-02 unit, paged-one-item, etc.); heap-observation laws with fx may need receipt adjustment once tests run.

Files edited are under 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store (prelude 🦀️.rs lines 73/77, fixtures 🧮️snapshot, the test files above, 3 Cargo.toml dev-deps). Helper script: 🗑️generated/store-r1/closefix.py.

## Status update 14:25 (lane store-r1)

Verified green by batch1 (real compile): document, engine-branch, engine-stage, initialization-runtime, one-item-publication, tests-01.

Edited but NOT compile-verified (blocked): tests-07, tests-10, tests-02, tests-06, message-ledger, presence, retirement, ephemeral, durable-group-tests, member-open-tests, tests-03.

Blocker: since ~13:50 every `repo cargo` call (also the MCP cargo tool, `-p semio-framework-hash`) exits 2 with "Repository Cargo cannot start natively ... refused before any capacity decision" (try_light_exec returns None). `repo tools verify` is green (22 pins). Needs the coordinator or an owner of the repo CLI.

Still to port once cargo works: bin-03 retained-clone-preparation fixtures (cursor `advance`/`close_step`, remove `last_turn_work`, fix misapplied `poll_turn!(..retire_owned..)` near line 296), durable-group fixtures (close_step/retire_owned, OpBinaryReceiving for CountedOp), member-open catalog E0308 and factory E0310, tests-10 struct fields, tests-02 hydration `replacement` removal and SharedControlledRetirement::new.

## Status update (tests-07 port, cargo still blocked)
- tests-07 sqlite snapshot + validation tests ported to the output-slot API via local helpers (`decode_native`, `encode_native`, `export_native`, `import_native`, `received`, `stage_failure`, `validated!`); `with_original_import` close step now goes through `fx`/`settled`.
- All store-r1 source edits are written but unverified: `repo cargo` still refuses ("installed repo is older than the checkout's Cargo contract"). Next: rerun the full batch (`🗑️generated/store-r1/run.sh`) once the probe passes, then record real before/after per crate.


## Final per-crate results (check --tests --keep-going, `repo cargo --store=shared --configuration=prototype`)
Verification: batch7 compiled every listed crate except bin-03 and bin-07; batch8 (`-p semio-os-store-tests-07 -p semio-os-store-tests-03`) exited rc=0. Confirmation of all 17 together (batch9) was queued behind the fleet memory gate when this was written.

Common root cause: production retirement became effect-driven (`close_step(body, effect)` returning `RetainedWorkPoll`, `RetainedAllocationEffect`, reply-based factories, output-slot native snapshot receiving). Tests/fixtures were adapted; no production API was reverted.

| Crate | Before (first error) | Root cause | Fix | After |
|---|---|---|---|---|
| document | E0599 `as_ptr` on String | hydration struct changed (no `replacement`, private fields) | deleted stale authority/replacement tests, use `::new(..)`, `fx(..)` close wrappers, `ControlledRetirement::retain(ArcLease::new(..))` | green |
| durable-group-tests | E0050 `close_step` arity | trait + `OpBinaryReceiving` required on fixture ops | `_body` param, `original_decoded_operation_receiving!(CountedOp)`, added `semio-os-dsl` dev-dep, `fx` around `retire_snapshot_read_erased` | green |
| engine-branch / engine-stage | E0308 | effect-driven close results | tests ported to `fx`/`settled` | green |
| ephemeral | E0061 (2 args) | `SharedOriginalStorage::admit` is Send+Sync-bound; factory type is the allocation-return storage | `SharedOriginalStorage::from_cold(value)`, `fx` wrappers | green |
| initialization-runtime | E0308 | poll results | `.result` / `fx` | green |
| member-open-tests | E0308 | `artifact_retirement_admit_owned` returns `RetainedWorkOutcome`; `MemberFactory: 'static` | `fx`, `map_err(into_value_error)` on the poll branch, `+ 'static` bounds | green |
| message-ledger | E0061 | cursor/owner close through effect | `fx`/`poll_turn!` with `into_value_error` | green |
| one-item-publication | E0061 (3 args) | one-item preparation API | tests adapted | green |
| presence | E0593 closure arity | `poll_turn!` needs `RetainedCloneGrant` | `.retained_grant()` | green |
| retirement | E0061 | `close_*_step` take effect; some return `Result` not outcome | `fx`, dropped wrong `.result` | green |
| tests-01 | E0425 `SNAPSHOT_READ_TURN_RESERVE` | constant removed | reserve derived from the current API | green |
| tests-02 | E0050 | trait arity; hydration `new(..)` | as document + planning literals (`replacement`, `supersessions`, `capacity_ledger`) | green |
| tests-03 (bin-03) | E0407 `last_turn_work` | removed from cursor trait; store preparation trait keeps it | inherent `advance_inner`, `OriginalReceivingPrimary`, `close_step(_body,effect)`; engine store named via `semio_os_store_testing_prelude::ArtifactStore` (the doubles wrapper lacks the `*_demands` fns) | green (batch8 rc=0) |
| tests-06 (bin-06) | E0422 `PersistedDocumentHydrationIdentity` | struct moved/private fields; factory + visibility owner rewritten | ported laws, removed accidental duplicated test block, `fx` for batch publication close, `body` argument for registry `step` | green |
| tests-07 (bin-07) | E0433 `original_close` + ~116 errors | sqlite snapshot codec/host use an output slot and `RetainedWorkOutcome<(),SqliteStageFailure<..>>`; `receive` takes `(output, FnMut(slot,out,progress,failure,native,body))` | local helpers `decode_native/encode_native/export_native/import_native/received/stage_failure`, `validated!`, `owner_step!`, close via `crate::original_close::close_*` | green (batch8 rc=0) |
| tests-10 (bin-10) | E0277 `OpBinaryReceiving` | fixture op lacked receiving impl; close fns return `Result` | `original_decoded_operation_receiving!`, `fx` wrappers | green |
