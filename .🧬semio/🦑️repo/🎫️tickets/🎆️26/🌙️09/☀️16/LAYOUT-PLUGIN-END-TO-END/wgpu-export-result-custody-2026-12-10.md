# WGPU Export Result Custody

`WgpuTypedOperationDrive.observe` acknowledges every page from `scanTypedOperationPages` but retains none of its payloads. React routes lane 9 through `TypedOperationRouter`, retains download metadata under receiver, operation and generation, and delivers it at the matching operation completion. The WGPU bridge has no matching segmented-download port. Thus acknowledging a download page loses its metadata; the observed empty admission does not by itself establish whether that page was reached.

The native kernel also drops `ExchangeOutcome` from `advance_product_replay` both in `KernelClient` and in the idle pool runner, although the claim branch can run the original actor before terminal. Those outcomes may contain frames, effects and typed pages; an exact owner and frame-pump handoff is needed before preserving them.

No production edit or test was made. Passing a segmented marker to the current WGPU shell without its chunk port would produce a broken download; returning success at admission would continue to lose the terminal.

## Implemented intermediate custody

The WGPU typed drive now retains lane-9 pages via the shared typed-operation router before issuing their ACK. The original instance owns a bounded set spanning pending metadata and completed downloads; the matching channel completion transfers its download to an instance queue, and actor retirement retires that queue. A handle subscription notifies the frame host; the handle lends chunks through the shared shard-client broker. All existing typed-drive callers now await acceptance. The shell delivery consumer is separate work in progress.

The targeted `repo test-file` did not execute the test: its captured-source runner refused an unrelated `@tailwindcss/vite` import while loading a CAD Vitest configuration. A targeted typecheck was requested and remains pending. The neutral fixture-based regression has not yet been executed.
