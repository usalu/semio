# Host Capacity Observation Ordering

A focused grant lifecycle test uses deferred observation promises and a language-neutral JSON fixture. Completing request 2 with 500 MiB before request 1 with 1,200 MiB caused the older completion to replace the newer grant value. SQLite independently selects the latest successful request by sequence and returns 500 MiB. Before the fix, the test failed with expected 500, received 1,200.

Each heartbeat now assigns an increasing sequence before starting its observation. A non-null observation is applied only if its sequence exceeds the last successfully published sequence. Failed or null readings do not suppress a valid older reading, and the existing holding guard prevents late completions from recreating a cleaned-up grant. Stale completions cannot alter the grant, statistics, growth decisions, or phase marks. Observation measurement, pressure and admission policy remain unchanged.

`repo tools exec bun -- test './🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/⏱️observation-order/🟦️.test.ts'` passed after the repair: one test, seven assertions. The same test failed before it. The command waited for the ordinary host capacity gate and was admitted; no live Hub process was disturbed.
