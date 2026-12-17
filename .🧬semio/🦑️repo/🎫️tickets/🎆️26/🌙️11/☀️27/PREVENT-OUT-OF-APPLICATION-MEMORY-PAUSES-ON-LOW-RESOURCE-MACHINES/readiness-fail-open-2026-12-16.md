# Readiness Wait Fail-Open

The earlier `codex-memory-pause-2026-12-16.md` records that a long capacity wait keeps readiness queued. The live sidecar readiness loop contradicted that: after the configured wait, it set `memoryOk` true even if the current memory observation was low. This readiness path can launch the native bootstrap shell directly; a downstream gate cannot account for resources spent before that gate is reached. The prior report and live source differ; this investigation does not establish how or when the difference arose.

A simulated low-memory readiness run advanced the clock beyond the wait threshold. Before the fix it invoked the native stage; afterward it remained queued with `memory-low`. The loop still reports prolonged waiting and observes already-running stages. This changes neither host pressure sampling nor the gate reservation model.

The focused pinned Bun regression passed after failing before the change. A broader test invocation was stopped after it entered real subprocess tests; it did not complete and is not reported as a passing suite.
