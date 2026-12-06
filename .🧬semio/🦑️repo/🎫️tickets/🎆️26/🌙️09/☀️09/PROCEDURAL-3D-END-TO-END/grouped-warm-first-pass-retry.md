# Grouped Warm First-Pass Retry

A warm live-source grouped plan may retry its first failed pass after the existing source-drift diagnosis, provided it has no independent jobs, runs serially, has not begun publishing effects, and has linked no component. The failed child and streams must settle before diagnosis. The grouped retry re-admits the Cargo graph and refuses a changed graph, because subsequent pass graphs were already planned. Single-pass behavior remains unchanged. One local slot with one profile and no live fleet is serial as well as the explicit serial mode.

The shared source witness records announced source versions without selecting a version until later checksum-based receipt construction. A failed unlinked attempt therefore does not select provenance or publish a component. This optimization remains conditional on the existing bounded drift diagnosis finding actual evidence; it does not promise to diagnose every source change.

Changed owners: `🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts` and `🔁️failure-churn/🟦️.ts`, with the latter owner’s test, neutral fixture and fixture schema in `🔁️failure-churn/🧪️tests/`.

Verification: failure-churn suite passed 43 tests and 176 assertions using `repo tools exec --light bun -- test --config /dev/null <failure-churn test path>`. The independent SQLite oracle and AJV validate the neutral grouped eligibility fixture; the same suite checks unchanged graph admission and rejection of changed graphs. The component-pass mixed-compiler oracle passed one test and 32 assertions using the same runner with `--test-name-pattern` for its test name. Bun TypeScript transpilation of the production driver succeeded. Root independently checked the scoped diff and failure-churn suite.

The actual streaming driver integration suite was not run: direct light execution and the process Script entry both refused with `Original parent Script process invocation required`. The managed test-file entry waited on unrelated edit-health work and was cancelled; no compiler or live process was started or modified. Thus the fixture covers the decision and graph admission but does not establish a full driver execution.
