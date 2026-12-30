# R13 Vite phase diagnostic

The ticket-local `site/vite-node.mjs` now enables telemetry only with `RASTER_VITE_TRACE=1`; without it, the existing worker config and progress behavior are unchanged. The separate `site/vite-phase-trace.mjs` records config, parent Rollup and worker lifecycle phases, elapsed time, concurrent worker count, worker entry-path hash, worker module count, Node instantaneous RSS/heap/external/array-buffer memory and Node RSS high-water. Logs use the prefix `RASTER_VITE_TRACE`. A fixed event cap with an omitted count bounds output. Worker plugin factories and plugin arrays are retained via Vite's normal nested plugin resolution.

The language-neutral two-worker source lives in `site/vite-phase-fixture/`; `site/vite-phase-trace.test.mjs` builds it both without and with telemetry using the selected frozen tree's Vite. It checks distinct start/close IDs, matched lifecycle, parent phase, no active workers after close, a preexisting worker plugin called for both workers, the actual two worker programs and byte-for-byte identical emitted files. Outputs are created under ticket `🗑️generated` and removed on completion.

Red: the required module was absent in run 20261228T134139905Z-48577-dq6i0o. Final green against B's installed Vite 7.3.7: 20261228T134331066Z-63895-0lyy6v. The test command from the live root is:

```sh
SEMIO_LANGUAGE=en repo tools exec --light node -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/site/vite-phase-trace.test.mjs' '/Users/ueli/.l/raster-bundle'
```

For the next already-coordinated governed Node production attempt, set `RASTER_VITE_TRACE=1` on its existing `repo capacity run` invocation; keep its memory and CPU reservation, environment, source-parity preflight and output custody. No separate production build is needed for phase telemetry. Logs report Node only, so use the Warden's process-tree measurements for the whole build. Worker lifetime overlap is observable; causation or memory saving is not established by overlap alone. A build which errors before Vite calls a close hook may have no matching close event; the final omission count also matters.

No frozen B or Pages file was changed, and no production build, browser or download was launched.
