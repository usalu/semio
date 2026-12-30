# Planned graph handoff environment

Release 20261227T094757793Z-41808-l14oih finished its selected graph but its captured command reported that a host plan was required. The earlier recapture-parent fix supplied a cloned issued environment to planning. The planner wrote its handoff into that clone, while the actual child launch still read process.env; the plan never reached the child. This was a regression in the recapture-parent fix.

The planner now gives each execution a separate scoped environment containing its verified plan handoff. RepoScript explicitly passes it through planned capacity admission, the owned invocation, capacity grant, kernel selection, and captured child. Nested scopes do not mutate or delete their parent environment even on failure. The child still authenticates the issued parent and verifies the handoff slice size and SHA-256; those checks were not relaxed.

The initial focused red receipt was 20261227T115101297Z-78021-2m3p4b. The final plan handoff, snapshot parent and reader suites passed 14/14, receipt 20261227T115244120Z-81730-x989an, including tampered-slice refusal and foreign-parent refusal. The existing recording/admission suite and handoff suite passed 11/11, receipt 20261227T115302733Z-82335-j36l3p. No full release retry or service change was made.

## Candidate snapshot continuation

Promotion receipt 20261227T120329344Z-7586-rwxux2 verified a staged candidate by starting a root-source snapshot. The snapshot bootstrap discarded the candidate partition pin as if its continuation were an independent command. The new continuation holds a separate authenticated lease on the same group, checks its door and group identities, and releases it after the child exits. Independent commands still discard pins.

The red regression 20261227T121111502Z-27524-ei2moi observed the child receive no group. Focused snapshot continuation, root execution, and cancellation passed 3/3 in 20261227T121416089Z-35771-pmwdlb; caller isolation, planned handoff and snapshot read suites passed 16/16 in 20261227T121416092Z-35772-jhazna. The broader four-suite run 20261227T121335713Z-33901-c0nlk4 passed 71 and failed two separate existing snapshot expectations: land overlay includes 🌎️hub but snapshot policy excludes it; an unverifiable-result test received a different failure before its expected notice. No service promotion or restart was performed.

## Broader snapshot suite diagnosis

The land overlay declares 🌎️hub but the static snapshot policy omits it. Current effective snapshot roots include it through workspace/dependency discovery (receipt 20261227T121545865Z-39522-8v2dwa), so the current BIM capture includes it; declaring the root directly would preserve the stronger overlay-closure invariant independently of Cargo roster changes.

The unverifiable-result fixture points the source-snapshot native worker at the Bun executable before capture. Bun emits help instead of the worker protocol and capture fails at the bounded output check, before execution and verdict judging (receipt 20261227T121529969Z-38661-ik52j3). The fixture should introduce its failing observer only after capture, or inject a failing verdict observer, so it actually tests the intended notice and lane release. Neither failure runs through the continuation pin change.

The snapshot policy now declares 🌎️hub explicitly. The notice test sets its invalid source observer only after the pinned-tool notice, so capture completes and the intended result-verification failure is observed; it checks both the notice and lane release. The focused cases passed 2/2 (20261227T121713250Z-43331-46vo7s). The complete snapshot, closure, handoff and snapshot-reader suites passed 75/75 (20261227T121758420Z-45493-8y1t3o), including Python digest/closure oracles. An earlier combined run passed 78/79 (20261227T121725525Z-43822-gz3bjl): the unrelated real-launcher caller test unexpectedly initiated implementation promotion and timed out after five seconds, and its runner reported stopping its dangling child. The caller suite had independently passed in 20261227T121416092Z-35772-jhazna.
