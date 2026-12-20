# Browser stage capacity and receipt observation

At the observed capacity cut the active Grid2D `stage:boot-components` process PID 7497 had already received a 2,048 MB reservation; its only child PID 8124 was the reaper, and the stage result was absent. Its request declares `grid2d`, `prototype`, `per-component`, `freshLane=false`. The boot log showed source admission activity but had not yet reported a Cargo child. This is a stage grant, not proof that a separate Cargo subgrant or guest compilation has started.

The capacity ledger separately listed an earlier 3,584 MB Cargo waiter blocked on memory and subsequent batch work held by queue ordering. Semio generate PID 6943 was among waiting work. The sample changes over time, so these rows are not a prediction of completion. No process or reservation was changed.

The current shared `.cache/b/p/m/browser/prototype/modules` contained only shard/vendor support at inspection; a bounded scan of that browser root found no descriptor naming plugin `wfc`, and the `c` source-cut products root was absent. The earlier retained `d48cdf…` tree is a descriptor-emitter artifact with its compilation receipt, not a WFC guest publication. The normal stage may reuse any current, valid emitter or component through its existing receipt and source-freshness checks; no complete matching WFC component receipt was established for substitution, and native host test artifacts are not guest Wasm.

The canonical native MCP host `.🧾️store/build.json` and `dist/build` remain absent at this check. Parent reported no externally published host receipt observed this session. The separately owned `repo dev mcp stdio os` process PID 23868 was present in the capacity ledger; its stdin was not used. No new build was started.
