# Capacity Startup Profile: f542 and 4165

Seven rotated fresh-process calls per command used the same host, a private short physical machine-state directory and private scheduler/capacity paths. Installed Bun and the genuine dependency generation were read through existing physical custody; no global caches were flushed. First observation means first process in this run, not an OS-cold or disk-cache-cold experiment. The programs were frozen and hashes checked before and after.

| Subject / command | First ms | Median ms | Range ms | Exit |
| --- | ---: | ---: | ---: | ---: |
| f542 debug, scoped capacity help | 882.03 | 7.11 | 6.91–882.03 | 0 |
| 4165 debug, scoped capacity help | 675.59 | 6.88 | 6.40–675.59 | 0 |
| f542 debug, version | 9.14 | 6.63 | 6.18–9.14 | 0 |
| 4165 debug, version | 7.45 | 6.30 | 5.95–7.45 | 0 |
| f542 debug, `capacity run --memory=0 -- /usr/bin/true` | 43.98 | 43.05 | 42.77–44.84 | 1 |
| 4165 debug, same refusal | 10.42 | 10.36 | 10.09–10.44 | 1 |

The first help samples were large outliers under real host activity and should not be called cold-disk latency. Profiled `cli.dispatch` self before `capacity.native.usage` was 37.3 ms on f542 and 4.8 ms on 4165. The latter was built after moving syntax parsing ahead of policy construction. The reused JSON labels the second subject `optimized`; **both are debug builds** in this comparison. Exact paths, hashes, individual rows and profiles: `🗑️generated/routes/capacity-startup-f542-4165.json`.

An earlier seven-process comparison with optimized released a0e4 (source 6eb4) gave medians help 5.34 ms, version 5.29 ms, same refusal 148.72 ms; f542 debug was 7.48, 6.94 and 44.57 ms. The release executable used the retained Bun door for refusal, with 64 ms in `door.light-load` in one profiled run. Different cuts, optimization modes and routing make those numbers observational, not a controlled compiler optimization estimate. See `🗑️generated/routes/capacity-startup-f542-a0e4.json`.

For attribution, an independent ticket actor linked the current debug request rlib and called the real `Policy::from_host_policy`: seven first calls had median 36.36 ms, while subsequent calls in those same processes had median 6.763 ms. This supports the policy-validation cost as an explanation of the f542 reduction, but is not a trace proving the exact cost inside f542. `🗑️generated/routes/capacity-policy-profile.json` pins actor, rlib and input hashes. A separate direct current-debug serde_json probe measured the real 122,321-byte host schema parse at 1.60–1.94 ms per fresh process; reading it from the warm filesystem was 0.026–0.319 ms. The 24,587-byte build policy parse was 0.35–0.46 ms and 2,618-byte request contract parse 0.065–0.139 ms. `🗑️generated/routes/capacity-source-json-profile.json` has per-process samples. These are isolated leaf timings, not instrumented slices of the public binary.

Residual `usage_fault` still calls `policy_holds`, which reads and parses the on-disk host schema and compares it with parsed embedded schema; it also checks the relevant build policy and request contract. A possible measured next slice is bounded physical reading followed by an exact embedded-byte fast path; if bytes differ, retain the existing semantic JSON comparison. A whole-build-policy equality fast path must retain the current `hostCapacity` subtree fallback, so unrelated edits remain acceptable. Tests must cover exact bytes, equivalent reformatted JSON, changed relevant and irrelevant fields, physical replacement/cancellation and both languages. This preserves current source authority; the estimate is limited to the separately measured parse cost, not the full 4.8 ms self span.

## Selected-source fast-path successor

Seven rotated fresh-process calls compared debug `4165fd0a19ff` with debug `87c3c7736f47` using the same private state and no OS cache flush. Invalid-memory refusal median changed 15.02 to 9.13 ms (ranges 12.69–19.13 and 8.53–9.86); profiled self before native usage changed 8.3 to 1.4 ms. Help medians were 9.49 and 9.23 ms, version medians 9.44 and 8.81 ms. Both produced the same exit statuses. The reusable JSON names the second subject `optimized`, but both are debug; see `🗑️generated/routes/capacity-startup-4165-87c3.json` for paths, hashes and all rows. The paired source-drift matrix passed separately in `capacity-policy-source-differential.md`.
