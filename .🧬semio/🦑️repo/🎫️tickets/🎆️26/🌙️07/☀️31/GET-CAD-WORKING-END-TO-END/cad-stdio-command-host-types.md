# Command Host And Adjacent Type Health

The g1-m14 report at 1796325866623 records command-host TS2322: `machineOutputV1` intentionally exposes a write-only sink, but `runReadOnlyHostStatusV1` inferred a full Node WriteStream from its default. Its actual implementation only calls `write`. The status owner now types that default to the consumed string-writing interface; it does not change the result stream or runtime logic.

The global preparation test now binds its original file observation to a variable before passing it. This preserves the `fact` data and real call while satisfying the structurally typed consumer without the object-literal excess-property error. Both live ledger test calls now provide `sinceMs: undefined`, matching the current required pin contract without protecting any age range or changing the tested cleanup.

A light TypeScript compiler witness extracted the actual status sink default and reproduced a rejected narrow sink before the change, then passed after it. An isolated real `runReadOnlyHostStatusV1` invocation wrote the correct unavailable JSON to a narrow custom sink. The existing global preparation suite passed 2 tests with 9 assertions, and the scoped diff check passed. The ledger native-image test and full project typecheck were not run; edit-health and other reported files are outside these checks.
