# RS30: restage PN1c, N5d, N6, H448a7 (12/05)

Precheck OK for PN1d, N5e, N6b, H448a8 and for the stages that name them (US1b, H469c, H388f1c, H388f3b, M1b).

- PN1c -> PN1d: checkout-test tests fixture signature hand-merged (stage's declineUnpinned/room/rank kept, live's removal of `wait` kept). Base is live now.
- N5d -> N5e: `🚀️offload/🟦️.ts` re-applied onto live's refactor (prepare()/offer budget, cache health probe). Clock, breaker, probe lease, spans kept; `late()` now returns an unsettled outcome (the offer settles once); probe released in finally. Base is live now. `after` of US1b and N6 rewritten to N5e.
- N6 -> N6b (stage.json id was `stage`): offload file rebased onto N5e's tree (chain-dependent, N5e is in `after`); the cause-memo check gets `leave(...)`. New module-base test fixed: `tree()` accepted undefined rows (TS2345) and the land harness's TMPDIR lies under the overlay (an ancestor workspace marker), so the test and its Python oracle now plant an invalid `package.json` at the scratch root as a climb blocker.
- H448a7 -> H448a8: edit-health tests import line merged (editLanesOfV1 + editOutcomeOfRegistryV1 kept with live's scope imports); land gates merged (2 hunks: owner-inputs export + live's docstring and baseline host import). The gates base was a landed U3f tree, which the precheck treats as a chain base; the real merge is done anyway. H448a8 gates merge also clean against GVF1's tree. afters of H469c, H388f1c, H388f3b, M1b rewritten.

## Proof (one overlay, nice 15, union of the 4 merged onto live, deleted)
- Typecheck of 40 staged scripts: 15 errors, the same 15 on live (checked by typechecking those files on live). 0 new.
- Tests: breaker 3, fallback 5, spans 2, endpoint-breaker 5, ranked 1/1/1, placement 12, pre-submission 3, checkout-test 37 (of 38), cause 4, breaker-deadline 2, registry-change 14, edit-health 35, module-base 2 (after the fix). Land tests 71/75, 4 timeouts at load 45-55 (same as RS18).
- Not proven: N5e/N6b offload cluster tests beyond the above; `moduleBaseV1` in the real wrapper; a stray probe lease in the command offload path (`openOffloadSessionV1` caller at the command function) is unchanged from N5.
- Overlay writes: only new module-base files; live was checked and holds none of them.
