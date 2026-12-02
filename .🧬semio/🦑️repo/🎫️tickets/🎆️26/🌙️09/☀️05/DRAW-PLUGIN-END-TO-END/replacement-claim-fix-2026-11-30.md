# Replacement commit stall: which gate refuses, who holds it (2026-11-30)

Evidence: `🗑️generated/replacement-stall-g31.log` (878k lines, only 33 `typed-operation silent` and 13 `document load stalled` lines; 876k are `typed-operation slots live=2/64`).

## Hypothesis check (publication claim)

Refuted for this log. `try_claim_publication` in `commit_store_replacement_candidate` runs only when `active.mounted_genesis` is `Some`; every stalled line says `mounted_genesis=false`. The `claims ... held_items 7 held_copy 2040 held_fuel 7 claims 1 serial N core_wire true renewable false table[states [3,0,0,2,...]]` text is NOT a publication claim: it is `cx.silent_gate_claims()` = `OriginalReturnBudget::debug_summary` plus the return-escrow table (`🔨️modules/🧵️job/📬️outcome/🪙️budget`, `🪙️return-escrow`). `claims` counts live Source return-escrow rows, `renewable` is `claims==0 && held_*==0`; states 2/3 are committed/settled escrow rows. `plugin_turn_admitted` is not it either: the diagnostic's `funded=Some(true)` for both archive and replacement, and the replacement is already `CandidateReady`.

## The gate that refuses

With `mounted_genesis=false` the commit goes through `ToolOperations::admit_document_window_reset` (`🧵️instance/👷️jobs/📥️staging/🔁️document-replacement`), which answers `Ok(false)` until `ToolCancellationIssuer::renew_scope_generation` swaps the app cancellation scope. `renew_scope_generation_once` (`♻️cancellation/🎟️issuer`):

1. first call cancels the whole scope generation (`cancel_scope_generation`), so every live interactive lease is cancelled;
2. every later call returns `Ok(false)` silently until the registry is EMPTY (`state.occupied`, `keyed_*.occupied`) and no lease aliases the canonical registry (`Arc::strong_count` of state, generation, active all 1).

So the commit waits for every live cancelled lease to finish retiring and release its registry slot. The commit then returned `Progress(empty)` with no trace of which of these refused.

## The holder

The late `typed-operation silent` lines (units=131072, 262144, 524288) name exactly one operation: `op 704 'setCamera' Retiring ... term=true`, every other flag false, Source return budget `claims 1 held_items 7`, escrow table states `[3,0,0,2,...] acknowledged 0 free 30`. `live=2/64` slots, nothing else moves. Earlier (line ~5788) the same op was `Worker rej=true/true` (birth admission pending), i.e. the gesture op was born, then cancelled by the scope renewal started by the very replacement it now blocks, and then never finished retiring. Its lease keeps the cancellation registry occupied, so `renewal_blocker` is "a live tool lease still aliases the cancellation registry" and the commit never starts. Mutual wait: replacement commit waits for op 704's lease; op 704 retires only when its retirement unit progresses.

## What is NOT proven

Why op 704's own retirement unit never progresses cannot be derived from the log or the code alone: `retire_typed_operation_run` and `MountedTypedCommandFullOperation::retirement_step` have about ten silent `Progress(empty)` / `Blocked` exits (grant not funding the quote, work quote not admitted by `with_original_effect`, `Blocked "original mounted authority awaits its typed retirement issuer"`, ...) and the old diagnostic printed none of the owner state. The standing Source return claim (`claims 1`, `renewable false`) is the strongest lead: a settled/committed escrow row of the cancelled gesture that is never redeemed. I did not change retirement semantics on a guess.

## Changes (diagnostics make the next probe name the exact owner in one line)

- `🗃️document/🧾️store-replacement-vocabulary` + `🔁️store-replacement-admission-and-member-drive`: `ActiveArtifactStoreReplacement.wait_gate: Option<&'static str>` and `wait_on(gate)`.
- `🪜️maintenance-ladder/🦀️.rs`: `commit_store_replacement_candidate` and the step admission now record the refusing gate (turn grant does not fund the step; mounted publication claim holder via `ToolCancellationLease::publication_claim_holder`, which had no caller; window renewal not admitted) and clear it on the next funded step. `document_load_diagnostic` prints `wait=... window_reset_wait=[gate [op id 'verb' Stage waits on <owner>, ...]]`.
- `🧵️instance/👷️jobs/📥️staging/🔁️document-replacement`: `ToolOperations::document_window_reset_wait` composes the gate (loan admission, issuer not ready, `ToolCancellationIssuer::renewal_blocker`, swap in progress) with every live typed operation and its retirement owner.
- `🧵️retained-command/🔄️full-operation/🦀️.rs`: `MountedTypedCommandFullOperation::retirement_blocker()` names the first owner keeping an operation from retiring, in the order of `retirement_step`.
- `🧵️instance/🔌️plugin-app-impl`: `typed_operation_diagnostic` prints `retire_blocker=<owner>` per operation, so the `typed-operation silent` line for op 704 names what it waits on.
- Law `window_renewal_names_and_awaits_a_cancelled_retiring_lease_then_commits_when_it_retires` (`🪟️window/🫧️transient/🧪️tests/🔁️document-replacement`, runs in package `semio-plugin`): a renewal is held by a live lease, cancels it, names the blocker, and commits once the cancelled lease retires, after which a fresh lease claims publication. A full mounted fixture (pending replacement candidate + retiring gesture op) was not written.

## Results

Three compile grants used, none produced a test result:
1. `-p semio-plugin` run killed by my own `timeout 590` during the cold build (no result).
2. `-p semio-plugin -- window_renewal_names document_scope_renewal_cancels`: every changed production crate compiled clean (`semio-plugin-document-media` incl. `wait_gate`, `semio-plugin-retained-command-operation` incl. `retirement_blocker`, `instance-jobs`, `instance-docs`, `instance-ladders`, `instance-app`), then the `semio-plugin` lib test failed on ONE unrelated error: `wp2-declaration` imports `receive_media_artifact_fault`/`receive_media_output`, which are `cfg(any(test, feature = "media-turn-testing"))` in `semio-plugin-document-media`, and the plain `-p semio-plugin` invocation does not enable `media-turn-testing`. My law is cfg(test) in that lib (module `job_unit_1`) and needs `--features artifact-app-testing,media-turn-testing,reserved-producer-testing,original-actor-context-testing` (the set `tests-15` uses).
3. The same with those features: exit 75, `repo` refused to bind a snapshot because 23 live-tree files changed during the run (replica daemon). No compile happened.

The new law is therefore written but NOT yet compiled or run. Envelope/archive laws (`envelope_laws archive_load`) were not run (budget).

Also noted: the existing law `retained_window_input_document_scope_renewal_cancels_old_and_admits_new_work` expects a renewal to settle while leases are still live, which contradicts `renew_scope_generation_once` (waits for an empty registry and strong count 1). It probably fails at HEAD; it was not run. If it does, it encodes the pre-Oct-14 contract and either the law or the issuer is stale.

## Next run

`cd <repo> && SEMIO_LANGUAGE=en repo capacity run --memory=4200 --cpu=1 --jobs=1 -- repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-plugin --lib --features artifact-app-testing,media-turn-testing,reserved-producer-testing,original-actor-context-testing -- window_renewal_names document_scope_renewal_cancels`, rerun if exit 75. Then rerun the Import SVG probe: the `document load stalled` line now carries `wait=Some("the document window renewal is not admitted") window_reset_wait=[a live tool lease still aliases the cancellation registry [op 704 'setCamera' Retiring waits on <owner>]]` and every `typed-operation silent` line carries `retire_blocker=<owner>`. That names the owner that op 704 never closes; the root-cause fix belongs at that owner (hypothesis: the standing Source return-escrow claim of the cancelled gesture, `renewable false`).

Confidence: gate and holder 85% (code path + `mounted_genesis=false` + op 704 sole live op + `renewable false`); why 704 never retires 20% (not determinable without the new `retire_blocker` line); diagnostics compile 95% (production crates compiled), law unverified.

## Follow-up after probe g32 (granted publication retirement)

Probe result (coordinator): `window_reset_wait=[a live tool lease still aliases the cancellation registry [op 704 'setCamera' Retiring waits on its granted publication retirement]]`; the owner is `MountedTypedCommandFullOperation::granted_retirement_*` (`🧵️retained-command/🪟️mounted/♻️frontier`).

Code reading (no run could confirm):
- For a never-published gesture operation the granted retirement can only hold `completion`, `output_chunks` (both `Some` from `typed-command` admission) and receipts; `raw_input`, `reserved_producer`, `publication*` are `None`. Completion and output cells retire without waiting for aliases (`CompletionRetirement::close_step` returns the alias with `Arc::into_inner`, a non-last alias is a plain decrement), so these two owners cannot deadlock by themselves.
- `granted_retirement_step` answers silent empty progress when `publication_ownership_progress` or `original_retirement_receipt` is `Some`, when the quote is not funded by `mounted_policy.close`, when `cx.retirement_should_yield()` holds, or when `with_original_effect` does not admit its work quote. Receipts are returned only through `collect_original_receipts` (one family per collection, constructor before preparation before retirement); the stall trace proves no receipt is pending in the output, so a receipt stuck in a different family is excluded, but an unreturned receipt on the operation itself, an unfunded quote and an unadmitted work quote are not distinguishable from the log. The standing Source return claim (`claims 1`, `renewable false`, escrow rows 3 and 2) is consistent with an unredeemed escrow row of the cancelled gesture.
- Latent ordering defect noted, not changed: `retire_typed_operation_run` takes the granted path first whenever `granted_retirement_ready() && granted_retirement_pending()`, even if a worker session or refused admission is still open, and returns without trying the worker retirement when the granted path makes no progress.

I did NOT change retirement semantics: no static path proves which silent exit fires, and a wrong guess would hide it. Instead the diagnostics now split it:
- `MountedTypedCommandFullOperation::granted_retirement_blocker()` names the first granted owner, including `its unreturned preparation receipt`, `its unreturned retirement receipt`, `its completion cell, still aliased by a job clone` / `solely owned`, `its output chunks`, `its raw input page lease held by a job clone`; `retirement_blocker()` delegates to it, so the existing `retire_blocker=` and `window_reset_wait=` fields print it.

Next probe (g33): read `retire_blocker=` for op 704. Decision table: `unreturned ... receipt` means the receipt of a cancelled op is never collected (fix in `collect_original_receipts`/`advance_typed_operation_publication` gate at `plugin-app-impl:297`); `completion/output ... solely owned` or `nothing: its granted retirement is complete` means the step is unfunded or its work quote not admitted (fix: quote against `mounted_policy.close`, or run the lease retirement ahead of the granted publication retirement for an operation that never published, since the lease only needs `lease_retirement_ready()`, which already excludes every publication owner except the ones this branch checks).

## Runs this round (3 grants)
Runs 4 and 5: `repo` offline compile killed by SIGKILL under host memory pressure (16 GB machine, other agents' compiles; exit 137, not a compile error; run 5 had compiled 318 crates). Run 6: see below. No law result yet; the law from the first section is unchanged and still unrun. `SEMIO_SOURCE_SNAPSHOT_MODE=off` removed the exit 75 snapshot refusal.

Run 6 compiled the whole `semio-plugin` lib with all four feature flags (including the new `granted_retirement_blocker` and `wait_gate` code, no error), but ran 0 of 14 lib tests: the law lives in the companion test crate, not in the lib. The correct package is `semio-plugin-tests-12` (`🧷️companions/🍑️tests-12`, which `#[path]`-includes `🪝️mounts/👥️wp3-owners/🧪️test-hosts/👷️job/🦀️.rs`, module `job_unit_1`):

`SEMIO_SOURCE_SNAPSHOT_MODE=off SEMIO_LANGUAGE=en repo capacity run --memory=4200 --cpu=1 --jobs=1 -- repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-plugin-tests-12 -- window_renewal_names document_scope_renewal_cancels`

(correcting the earlier `-p semio-plugin` commands in this file). The three grants are spent; the law is still unrun, and no fix for the granted retirement was written because the owner inside it is not yet named.
