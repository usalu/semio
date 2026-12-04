# Graph worker progress relay audit

The graph host log contains one quiet `[graph-seal]` followed by serialization, expansion and publication timing, and the worker's memory report contains the same one-owner quiet verdict. Neither line includes an exact scope or PID correlation to the currently displayed `facts-hold` step. A prior or nested scope in the same worker or inherited service output remains possible. Therefore that seal is not proof the current hold finished.

Current slice-pool source caches the last worker `progress` message in `detail`; its independent heartbeat repeatedly calls `onProgress` with that detail and a separate `workerObserved` flag, even when no new progress message arrived. A memory message updates memory and liveness but does not replace that detail. Fresh host or memory activity can therefore coexist with repeated old client detail. This is a plausible mechanism, not proof of the active worker's present internal location.

After `facts-hold`, the graph loader computes the seal verdict and serializes and encodes authority outside a step, expands inputs within a `seal` step, writes temporary graph and authority within another, then renames inside the final `seal` step. Between these scopes are uninstrumented mkdir, timing and cleanup. After graph load, the worker awaits `flushClosureGraphsV1`, resident-native and compiler-runtime rechecks/finalizers, then optional fleet idle before sending `done`. A wait in any such area is not necessarily named by the previous fact step.

In current source, the worker's dynamic report import and graph loader's static report import resolve to the same repository pathname. This does not prove that the captured runtime's loader assigned one module identity; source remapping or distinct URLs remain unmeasured.

A focused reproduction should use the existing fake-worker pool harness: emit one facts-hold progress event, continue memory/heartbeat while a deliberately held post-seal promise awaits, and assert the parent repeats the old detail with `workerObserved=false`; then release and assert the actual terminal. Separately exercise the real captured loader's two report imports and verify a step registered through the graph loader appears in the worker's report. The first test proves relay semantics; the second detects an identity split. Neither should infer a live runtime outcome without a source-bound receipt.

No live process, graph, source or product was changed by this audit.
