# Dependency reading suite (Dec 14): 26 failures, all stale tests, now green

File: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧪️tests/👓️reading/🟦️.ts` (only file edited).

## Attribution
The 26 "failures" were 1 real failing test per root cause plus a cascade. The first failing test closes the shared process admission ("Original process admission closed - first failure ..."), so every later test failed with the same message. Each fix exposed the next root cause. Nine root causes, found by peeling in order:

| # | Test | Cause | Caused by scope change? |
|---|------|-------|-------------------------|
| 1 | all-scope barrier (first failure) | Ready receipts bind Source links to the neutral root (`consumer/neutral`, `neutralizeDependencyBindingsV1`, already in HEAD). Oracle used raw `plan.bindings`. | No (HEAD design, stale oracle) |
| 2 | same test, drift vectors | Producer reports through `sayCachingV1` (stderr); test captured via a `console.error` port. | No (HEAD) |
| 3 | issuer refuses copied Source | Producer now calls `isToolsSetupAllV1`; port missing. | No (HEAD) |
| 4 | unready rebuild retention | Same `sayCachingV1` vs `console` stale port. | No (HEAD) |
| 5 | selected retirement / pressure pin | `concurrentStoreIdentityV1` port missing. | No (HEAD) |
| 6 | stable execution fingerprints | Extracted function kept its `export` keyword (`new Function` syntax error); HEAD already exports it. | No (HEAD) |
| 7 | Store materializer / settlement group | `javascriptDependencyAnchorKeptV1` port missing for descriptor-group verify. | No (HEAD) |
| 8 | lock output, unsupported platform, lock command, aliases | `withPeerWrittenArtifactRelativeDirectoryV1` port missing; the lock-command test also needs its publish-instrumenting wrapper applied to the peer variant. | Yes: store roots now open through the peer-written variant (scope change) |
| 9 | Store lock command, aliases | Lock diagnostics go through `sayCachingV1` (`bootstrap.data-store-dependency-lock-*`), not `console`. | No (HEAD) |

The (unnamed) / "Store settlement worker" fail lines in the log are the deliberate child-process failures of the settlement law, not suite failures.
The all-scope behaviour (`{kind:"all"}`) was never at fault. Other agents' concurrent edits were not involved: the test file and publication/progress modules had no edits newer than their HEAD state relevant here.

## Fixes (test only, no production code changed)
- neutralised oracle: `neutralizeDependencyBindingsV1(plan.bindings, dependencyBindingRootsV1(...))`
- `sayCachingV1` capture ports (sync-incomplete, unready-rebuild-incomplete, store-lock-*) replacing the stale `console` capture
- ports added: `isToolsSetupAllV1`, `concurrentStoreIdentityV1`, `javascriptDependencyAnchorKeptV1`, `withPeerWrittenArtifactRelativeDirectoryV1` (plain and instrumented through a shared `instrument` wrapper)
- `export` stripped from the extracted fingerprint function
No new JSON fixture: these are port wiring fixes of existing fixture-driven tests.

## Results (`repo test-file`, no route refusals)
- reading: 86 pass / 0 fail (was 61 / 26)
- scopes 5/0, peer-roster 4/0, registry 77/0, stamp+provision 13/0, dependency-bootstrap 3/0, operations 22/0, requirements 1/0, storage 47/0, churn 7/0, closure 5/0: all pass.
- incremental (`🧾️incremental/🧪️tests/🟦️.ts`): SKIPPED (pinned python absent), not run; the producer file is a helper child program run by the storage suite.
- `repo typecheck` on 6 touched files: started, still in the shared fleet queue after ~4 min; I stopped it (my PID only) on the coordinator's memory-emergency order. Not completed. Rerun later: `repo typecheck <reading test> <🎯️scopes/🟦️.ts> <💾️storage/🟦️.ts> <🧾️incremental/🟦️.ts> <registry/🟦️.ts> <descriptor/🟦️.ts>`.

## Open
- typecheck (above); the incremental suite needs python.
- Logs under `$T/🗑️generated/reading-a-*` are mine, to be deleted with the generated folder at ticket close.
