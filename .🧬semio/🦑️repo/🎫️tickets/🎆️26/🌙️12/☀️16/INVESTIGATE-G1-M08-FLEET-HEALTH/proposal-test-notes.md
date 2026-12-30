# Promotion Proposal Test Notes

The local-based reconciliation patch applied in memory to three freshly read local modules with all hunk contexts matching at 19:48. This verifies patch applicability only, not syntax, types, or behavior. No source was written.

`proposal-regression.test.ts` is an unrun harness intended to apply that patch in memory through a Bun load hook and run three concurrency regressions. It asserts the candidate modules were actually intercepted and refuses changed patch context. Loader namespace, source-capture closure and plugin behavior remain unverified. A `repo test-file --dry-run` itself started a door promotion while waiting to grow its grant; ticket-owned supervisor PID 90811 was cancelled (exit 130) to release its lock. No dry-run result or behavioral test result was obtained.

Managed syntax and policy checks are pending as command sessions 37109 and 69958; poll their exact handles and inspect their exit status. The loose Git-object search is pending as session 31285. The queued generators can rewrite their own proposal reports when admitted, so preserve independent notes here.


At 19:51 syntax-check session 37109 completed exit 0. Babel parsed all three freshly reconciled candidate modules in memory. This does not establish type correctness, runtime behavior, lock safety, or shared-tree applicability after further changes. The generator refreshed its proposal files and comparison report; the independent dry-run cancellation notes above remain valid.


At 19:51 wait-policy check session 69958 finished with exit 1. Ajv rejected the proposed server-based schema because policy `texts.currentExactSource` is an additional property. The earlier direction of the schema difference was misread: the local schema contains that key while the then-read server schema lacks it. The proposal is invalid until the local message definition is reconciled with the server schema and Ajv is rerun. No shared source was changed.

Loose Git-object search session 31285 finished exit 0: 23,478 objects scanned, 8,648 blobs, zero skipped, no matches for the five digests. Packed objects and other storage remain unexamined; see `unpublished-loose-object-search.md`.


The corrected wait-policy reconciliation completed session 30632 with exit 0: Ajv accepted its in-memory policy, rejected the four invalid bound vectors, and Babel parsed its test file. The candidate restores `currentExactSource` into the server-based schema as well as extending the wait bound; it remains unapplied and runtime behavior is untested. This supersedes the earlier failed proposal, not the failed test result itself.


At 20:17 the in-memory proposal harness ran directly through `repo tools exec --light bun` against the live tree. Its first invocation was refused because the path lacked `./`; the second exposed an overly broad Bun onLoad filter, which was narrowed in the ticket harness. The corrected run passed all 7 tests, including three SQLite capacity-order/cancellation cases, stage demand, stage holder, and an assertion that both promotion and trampoline candidate modules were intercepted. Hunk contexts were checked before replacement. This is provisional behavioral evidence: the run was not sealed, no complete live dependency drift check or type check was performed, and neither candidate nor policy has been applied.


At 20:20 an expanded unsealed in-memory candidate run passed 10 tests / 44 expectations, adding the existing due-hook and staged-custody cancellation cases. The older test title says the due hook runs under the lock, but its assertions check only ordering and freshness; it must be renamed or updated when applying the deliberate lock-order change. The added fixture directory was explicitly redirected into the ticket generated folder. Full sealed, drift-checked and type validation still remain.


At 20:20 the expanded provisional run added the existing exact-source suite and passed 19 tests / 121 expectations, including refusal of held inputs, unresolved holes, post-load drift, stale command witnesses and explicit green adoption. Tests use isolated ticket-generated fixture roots. This remains a live-tree run without source-drift verification or type checking, not an applied or fleet-validated change.


At 20:21 the same provisional harness added the existing group-retry vector suite and its SQLite oracle: 34 tests / 151 expectations passed. The same live-tree, no-drift-check, no-type-check limitations apply.


At 20:24 the proposal refresh failed because its read-only g1-server mesh call timed out after 60 seconds. No refreshed remote hashes or new syntax result were obtained. The earlier candidate and 34-test result remain point-in-time evidence only; do not treat them as verification of the current fleet version.


At 21:37 the proposal generator freshly compared peer and local source with SHA verification and regenerated its candidate. At 21:38 the in-memory regression harness again passed 34 tests and 151 expectations. Ajv validated the paired wait-policy candidate and rejected invalid bound vectors. This remains an unsealed live-tree run; no source-drift or type check was performed, and neither candidate was applied.


At 22:40 a fresh peer-source request for the promotion reconciliation timed out after 60 seconds; it produced no new peer comparison or candidate validation. The held incoming promotion digest matches the earlier 21:37 peer digest, but that historical match does not establish the current server head.
