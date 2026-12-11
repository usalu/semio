# WGPU Native Progress Audit

The closure owner log identifies source digest `2dd65ddb256eb2e98347787c2b3c41373225281b15e67045a2719448b8d3f5e1` and warm generation `.cache/b/r/m/components/runs/wI6OyzQ` (lines 280–282 and 389). It declares four passes and four component builds. The actual run capsule has `l/unit-graph-prototype-00-lean.json` with 955 units and one root; the other three pass graphs have 722 units and one root each. These counts do not directly provide a denominator for the cumulative compilation and cache counters, which already exceed the first graph unit count.

At 29.6 minutes the owner reported 930 compiled and 668 reused, one running, no admitted wait and zero of four staged, compared with 922 compiled and 666 reused at 29.1 minutes. Earlier bounded memory broker waits cleared as other units finished. The log shows ongoing progress and does not establish a separate actionable stall. No first stage was ready at inspection. No build, graph query or process modification was performed.

## Staged Component Correlation

At inspection the owner reported two of four components staged and four local stage-cache hits. The live run capsule `wI6OyzQ` exposed only aggregate progress, timeline, Cargo logs and two incomplete provenance temporary files; no completed report or staging directory was visible. The temporary receipt headers identify Cargo requests for the main Sourcing component and slabs, but do not prove which two components have completed staging or publish artifact receipts. Exact staged identities, paths, sizes and digests could not be established from the available run evidence. Ambient default product files were not attributed by timestamp.

## Completed Run and Activation

The published `wI6OyzQ/r/report.md` reports all four prototype wasm32-wasip2 passes exit zero, zero failed units, twelve local stage-cache hits, and a passed final provenance recheck. The owner then entered `browser:extension-activation`, reading shared prototype component modules and capturing the extensions under `.cache/b/p/m/browser/prototype/runtime/wgpu/sourcing/extensions`. Its activation receipt at `.cache/b/p/m/browser/prototype/runtime/wgpu/sourcing/activation/🔣️receipt.json` lists Sourcing and the three extension IDs for prototype, with artifact and source-content digests. This is a shared runtime namespace, and its receipt does not establish a browser listener.

## Renderer Retry Route

The root request schema admits `--serve-existing` only for React and native, not WGPU. React `ServeScript.runExisting` is not a WGPU route. The received WGPU server API requires an actual held received source-cut capability; a digest or the finished default run alone does not grant it. The supported retry is the normal managed `repo ./📜️script.ts dev playground sourcing wgpu prototype` route after correcting the renderer plan. Its strict WGPU boot validates existing component facts and activation, invokes `ensureWgpuRenderer`, then verifies the live activation before starting the renderer server. It can reuse valid staged components but may refresh components whose current verdict requires it; no zero-build guarantee follows.
