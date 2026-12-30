# Scan Feed Schema

The graph owner imported a missing JSON schema. Restored `$defs.Route.const` with stage `generated` and scan `all`, matching the adjacent neutral fixtures and SQLite comparison. The graph daemon had already fallen back to its parent, so this restoration affects subsequent imports.

The fixture cases were independently evaluated against the parsed JSON in Node and all three passed. The repository test-file wrapper was invoked and remained pending; the graph daemon previously reported the missing import.

The held Play run terminated with exit 75 on the missing import; a fresh Play run was launched after restoration. The pending test-file invocation was cancelled to avoid competing for bootstrap capacity. A light Bun test using the repo wrapper passed: one test, six assertions, including SQLite comparison (run `20261220T084608794Z-22067-7pze9s`). An initial attempt without `./` was refused by the wrapper because Bun treats that operand as a filter; no test ran (run `20261220T084603060Z-21911-lf89ct`). The parent independently imported the actual TypeScript owner and validated four cases (run `20261220T084539590Z-21276-rwotsg`).
