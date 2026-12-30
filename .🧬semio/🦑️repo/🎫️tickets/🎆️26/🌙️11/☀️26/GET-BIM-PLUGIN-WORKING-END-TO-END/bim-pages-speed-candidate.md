# BIM packed candidate speed measurement

After the actual release is packed and verified, run from the repository root with its absolute candidate directory:

```sh
repo tools exec --light bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/bim-pages-speed.ts' --site /absolute/path/to/verified/packed/candidate
```

The runner checks for the packed site's `index.html` and `.semio-site.json`, serves it on an ephemeral loopback port using the repository static-site host, and runs House, Office and empty sequentially with the existing `bim-editor-speed.ts` defaults. It prints a unique directory under this ticket's `🗑️generated`, containing the three original per-model JSON reports. The reports retain their existing per-action p95 targets and `met` verdicts. The packed-candidate command returns failure for functional errors, missing or mismatched per-model reports, or a reported missed p95 action target. It runs the remaining models after a failure so all available measurements are retained. The site host is closed even when a model fails or the process is interrupted.

The marker check is not release provenance verification: supply the actual independently verified new packed candidate. No candidate benchmark has been run. The browser-free orchestration test `bim-pages-speed.test.ts` passed in run `20261228T013337497Z-81402-hwy3ir`, exercising sequential order, failure propagation and closure of a real loopback listener.

The packed-candidate gate and its renderer-free fixture were exercised together with the existing statistics and probe tests in `20261228T124903461Z-82025-p67je6` (7 tests, 38 assertions). The added test covers passing reports, a 17 ms result against the existing 16 ms hover budget, a missing Office report, and an Office report carrying a different model name. The listener-closure test uses a new HTTP connection independent of the client's prior connection pool. This verification exercised the gate and real loopback hosting before release bytes existed.

The same 7 tests and 38 assertions passed after the fixture path switched to platform-aware joins (`20261228T132750825Z-72709-a54yox`).
