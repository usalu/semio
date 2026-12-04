## Long-history native scope

The three existing laws are in the `semio-plugin-tests-07-2` companion package and are selected together by the ticket gate. Use one managed Cargo owner and a fresh consistent source snapshot after the active fixture edits settle. Record the snapshot hash, live-source drift, exact command exit, and each individual passing test line; a zero exit alone is insufficient if any named law is filtered out. Do not start until the current owner hands off capacity.

```sh
SEMIO_LANGUAGE=en SEMIO_REPO_SEAL=live SEMIO_SOURCE_SNAPSHOT_MODE=on SEMIO_OFFLOAD=never RUST_MIN_STACK=67108864 RUST_TEST_THREADS=1 repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --locked --manifest-path Cargo.toml -p semio-plugin-tests-07-2 --no-fail-fast -- the_authoring_replay_copies_bounded_bytes_per_operation the_authoring_replay_retains_capacity_independently_of_the_history_length the_undo_of_a_finalize_over_a_long_history_lands_through_the_driver > .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/🗑️generated/native-long-history-independent.log 2>&1
```

The source laws are in `🧪️time-travel-part-1/✅️acceptance-blocked-review-and-long-history/🦀️.rs`, under the plugin test companion. The previously completed OS replay and ledger cut `96e59f6ae075` warms shared framework dependencies, but it does not prove this companion closure is warm or cover these three laws. No long-history Cargo was launched during preparation.

The managed source cut `85f4f91a751c` exited 101 before any law: the mesh-model dependency contained two declarations of `fields` and two `PolygonMeshSource` retirement implementations, producing E0428 and E0119. The source cut predated 316 live-file changes, so it does not establish whether the current tree still has the same defect. No long-history test verdict exists for this run.

The fresh mesh-corrected cut `093d797efe25` compiled and ran all three laws. Retained capacity passed. Bounded copied bytes failed: 19,283,292 bytes across 100 operations versus 165,274,157 across 1,000. Long-history undo failed with original retained stock unable to fund its next history unit. These are actual behavioral failures; full terminal run exited 101.

The later five-law cut `8e87102695b2` passed census and retained-capacity independence, failed renewal with actual 30 versus expected 10, and failed bounded copying at 19,283,292 bytes per 100 versus 165,278,435 per 1,000. Undo failed at turn 16,490, phase 4, with 902,097,992 bytes cumulatively copied and 600 bytes remaining in both turn and total stock. The active unit made no progress before refusal.


Fresh per-unit census snapshot `8a32df5a6973` was admitted at 3584 MB after broker wait, but exited 1 in source admission before compilation: `redirectCapturedBuiltinReadsV1` reported `builtin-read-coverage-refused` because its rewrite did not count every built-in import. No law or per-unit verdict was produced. The exact output is in `🗑️generated/native-history-per-unit-census.log`; 18 captured files changed during the run, first `Cargo.lock`.


Fresh per-unit snapshot `3f18a9f67e1e` passed source admission and ran all five selected laws: both neutral support laws and retained-capacity law passed; bounded-copy failed at 19,282,876 bytes for 100 versus 165,274,525 for 1,000 operations; long-history undo failed at turn 16,487, phase 4, with 902,098,084 cumulative copied bytes and 508 remaining. The 1,000-operation replay unit copied vector was `[8787,377128,40725252,54799324,0,10502,40200,1259141,26593693,26616]`; 1,014 row appends copied 14,245 bytes. Exact vectors, attribution and failures are in `🗑️generated/native-history-per-unit-census-diagnostic.log`. The selected three-law binary ran 27.14 seconds. Sixty-five used files changed live, first `Cargo.lock`.


Transition census snapshot `fd032cee626e` failed before either law: `semio-plugin-tests-06` emitted E0277 twice at time-travel test line 308 because `TestMutation` does not implement `RetainedMutation<TestSnapshot>` required by the diagnostic `MutationApplyEdit` size expressions. Exact compiler output is in `🗑️generated/native-history-transition-census.log`. Forty-eight captured files changed live.


The failed diagnostic used the wrong family: `ToyHistoryApp` mounts `cold_mutation_apply_preparation_factory`, whereas `MutationApplyEdit` requires the unrelated retained-mutation contract. The corrected test-support probe reports the actual `ColdReplayEdit` and `NativeSemanticPreparation` instantiations and their fully qualified type names, alongside native receiving effect frame sizes. The test-only dependency path and root lock entry were checked; native compilation and the two-law rerun remain pending.


### Mounted live-base selection audit

Both measured laws create `long_replica`: four one-mutation seed edits followed by 100, 1,000 or 3,000 `SetCount` mutations in edits of at most 128 operations. The shared overwrite scenario changes seed mutation 1 (`setLabel`, `a` to `b`), commits it, and then `history_verb(undo)` authors the restored input. The measured `the history verb lands` pump is inside `history_verb` itself, not the subsequent `the undo lands` pump. `author_supersede` builds drafts for those restored targets and invokes `begin_derived_report_replay(drafts, None)`. The funded plan resolves the draft to its original mutation position and lowers `first_input` to that edit; here it is the second seed edit. Report initialization selects `live_base(first_input)` before traversing the suffix. This is the same entrance for the 100/1,000 copy measurement and the 3,000 driver law.

`live_base` may borrow the current head only when the requested prefix is the full live order; the tail cache only applies immediately before the final live edit; otherwise it selects the nearest retained prefix at or before the first changed edit, or genesis. For this fixture the valid prefix before the changed second seed edit contains at most one edit; neither the head nor the post-long-edit tail can be substituted for that prefix. An existing authentic prefix entry may avoid folding that one preceding edit, but cannot skip the subsequent long suffix whose inputs must be replayed under the restored supersession. The fixture and previous census do not record actual `first_input`, selected base length, or cache branch, so the exact branch/hit is not established by the current measurements. A bounded diagnostic at the Report-plan `live_base` selection, recording only those numeric values and an enum branch, would distinguish it without inferring a cache hit from aggregate operation receipts.


Corrected transition census snapshot `5cadd7b44bbc` exited before native compilation: Cargo preparation could not resolve `semio-framework-repo-remote-cache-status` because its inherited `semio-framework-schema-validator` was absent from the root workspace dependencies. No census law or size probe ran. Full diagnostic: `🗑️generated/native-history-transition-census-corrected.log`.


Corrected native census `00e3877ac92a`: neutral census support passed; bounded-copy failed at 19,283,710 bytes for 100 versus 165,270,185 for 1,000 operations. The 1,000 case recorded 1,004 births / 26,610,016 copied bytes, 1,004 retirement entries / 377,504 bytes, and 1,004 retirement exits / 0 bytes. The actual cold edit is 48 bytes and its `NativeSemanticPreparation` is 26,208 bytes; the native receiving effect frames for birth and semantic outcomes are 5,584 and 5,904 bytes. Test runtime was 10.38s; 73 used files changed live (first `Cargo.lock`). Full output: `🗑️generated/native-history-transition-census-workspace-fixed.log`.
