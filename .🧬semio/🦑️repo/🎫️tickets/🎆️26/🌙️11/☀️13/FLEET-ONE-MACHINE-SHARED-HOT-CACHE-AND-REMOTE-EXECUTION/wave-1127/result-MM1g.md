ready to land: MM1g-a (13 files) and MM1g-b (9 files) queued, precheck OK for both; overlay tests green, Rust wait-limit arm 22 tests green.

Stacked on MM1c-a2, JH2b, HR2b2, HR2b4 (law leaf and host leaf) and HR2c; staged under /Users/ueli/semio-wave-sp/1204/MM1g/{sa,sb}.

Before -> after
- Phase marks: link, serve, browser existed only as helpers -> called from the broker link admission (onLink), cargo launcher (assembly, execution, link), scheduler and bazel (serve) and browser launch.
- Prepare phases: a prepared plan kept its full reservation -> the resizer shrinks assembly/plan to the learned size; execution regrows through admission (grow:true) up to the granted size.
- Waits: bounded only by deadline/starvation -> `wait.ceilingMilliseconds` (policy 5400000) in the gate; typed en/de `memoryWaitLimit` refusal with cause `wait-limit` and wait facts. `hostWaitCeilingMillisecondsV1` lives in the law leaf, wrapper in the host leaf.
- Tests: phases replay law (Python oracle fixture regenerated), prepare (3), link-mark (2), call-sites (2), scheduler serve mark; gate 36, host-capacity 30, phases 14, scheduler 42, neighbouring suites green. Baseline failures not mine: artifact "managed finals cannot launch without physical headroom".
- Rust wait-limit arm compiled and tested unchanged (22 tests).
