# Process TypeScript Acceptance Check

The installed native TypeScript 7.0.2 compiler passed strict typechecking with the repository settings for both Process package entry points, the route oracle and all four Process suites. The check used `tsconfig-process-acceptance.json` against the live tree. Its exit status is in `d1201-process-native-typecheck-fixed.status`.

The first native run found a metrics slot inference error and an invalid XML character range diagnostic. The metrics slot now has its declared map lookup type. The test protocol now uses explicit XML 1.0 character ranges, including supplementary Unicode. Before the fix, the Python ElementTree oracle read a synthetic JUnit message with its emoji removed. The fixed report preserves the phrase and escapes XML entities while omitting null, vertical tab, a lone surrogate and U+FFFE. The protocol and metrics suites passed all 26 tests with 1,575 assertions in `d1201-process-ts-infra-tests.txt`.

The direct Bun rerun of the four Process suites passed 10 tests. The independent oracle verified all 34 retained routes in the same live-tree run. See `d1201-process-live-ts-fixtures.txt`.

The strict TypeScript check of the bridge and two example fixture suites passed on the live source with exit 0. `tsconfig-process-fixture.json` extends the repository root compiler settings and selects those three suites, preserving their real imports and types. Run from the repository root:

```sh
node --max-old-space-size=512 node_modules/typescript/bin/tsc --project '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END/tsconfig-process-fixture.json' --pretty false
```

This first check verified the bridge fixture oracle and demo and demo-session test source types.

The original Node compiler attempt exhausted its 1,250 MiB heap. The repository typecheck invocation waited on generated graph outputs. The native compiler provided a strict source check without that graph work.

A later repository typecheck scoped to seven named files captured a consistent source snapshot of 175,472 files. The compiler received SIGTERM before returning diagnostics. The command confirmed that all seven named files matched the live tree. The successful native TypeScript checks cover these files, including the browser debug stripping implementation and tests.
