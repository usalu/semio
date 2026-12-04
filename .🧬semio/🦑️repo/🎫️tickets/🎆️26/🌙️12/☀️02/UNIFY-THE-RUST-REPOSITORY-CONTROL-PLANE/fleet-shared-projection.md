# Fleet CLI Completion and Shared Projections

The Rust metrics ring reader now reads the header and usual metric-name table together, observes adjacent committed head rows together and materializes only requested columns. Head recovery still validates both stamps and finds a committed row when the published head lags. The public rates section and the full fleet observation use the same bounded Rust origin pool. Dashboard charts use the same reader. A scoped report retains completed origins on a timeout or documented scan bound and names the incomplete section in the selected language on stderr. Its JSON remains schema-validated.

The fleet source still obtains the signed scheduler table first. Cache counters, key-sample comparison and the working-tree code digest then start independently. On one live no-shared-store attribution sample, the old serial path took 2,300 ms for the cache call and 714 ms for key samples after the scheduler answered in 23 ms. A later overlapping sample started the three probes within 3 ms of one another. The cache and key probes individually took 801 ms and 2,866 ms in that sample. The cache server now offers the fleet view of its existing authenticated status resource using the same counters, claims and retention authority. Its test observed zero full-store usage reads on the compact path and the updated counter after a real request. The test did not require a rollout of the active fleet cache service.

## Completion Measurements

The binaries ran against the same active checkout and store. A first-process sample is a fresh invocation with existing host caches, while the warm samples follow prior calls. Full time ends at process exit. Reported command completion and complete source observations are tracked independently.

| Debug comparison | First before | First after | Warm median before | Warm median after |
| --- | ---: | ---: | ---: | ---: |
| Default, shared ring decoder change | 5,306 ms, partial | 5,857 ms, complete | 4,176 ms | 4,188 ms |
| Detail, shared ring decoder change | 4,109 ms, complete | 3,034 ms, complete | 4,365 ms | 3,971 ms |
| Default, decoder and scoped rates pool under greater contention | 5,632 ms, partial | 5,291 ms, partial | 5,243 ms | 5,731 ms |

In the last paired scoped rates run, the two warm calls reported 3 and 7 origins before, and 7 and 10 after. Those calls reached the read deadline, so the change increased coverage within the deadline in those samples. A separate SDK call to the optimized candidate returned all 16 origins and 47 rate metrics. The SDK independently recomputed the fleet totals from the origin rows.

The three-sample optimized standard benchmark after the independent signed reads measured 5,139 ms median action time and 5,254 ms median wall time under current fleet load. The one-second full-action objective remains open. Live remote cache and store requests each took several seconds in observed samples. The unchanged deadlines retain failure visibility when the live source is late.

## Contracts

Six native metrics tests passed, including repeated selected columns, torn records and the lagging head at a ring wrap. Fifteen TypeScript and independent Python tests passed with 1,403 assertions, reproducing the language-neutral ring bytes and projections. The Windows GNU metrics check passed. The isolated native and Bun rate commands agreed on closed output and bilingual rendering, including empty, missing and resumed stores. An authored over-capacity fixture retained the correct available totals and produced the localized partial observation diagnostic.

The signed scheduler and cache fixture verified concurrent acquisition and the exact cache/sample facts. The compact response fixture independently validated its schema with Ajv and checked that token access and fresh counter values were preserved. The dedicated proof executed on its isolated server. The exact debug public executable with the partial diagnostic had SHA-256 `1cafbdfe77ca7589f940c460b8153a4ecbfa61d4c409f9fa4d3300890d20ee39`.

[Paired public completion harness](measure-fleet-projection.py) · [Official MCP client proof](verify-fleet-rate-sdk.mjs) · [Independent public fixture](verify-native-fleet-rates.ts)
