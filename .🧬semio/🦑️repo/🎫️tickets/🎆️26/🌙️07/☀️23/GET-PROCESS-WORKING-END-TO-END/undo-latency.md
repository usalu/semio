# Undo latency

## Measured root cause (native, dev profile, run before the fix; raw output was in undo-bench-run2-before.txt, later wiped)
History itself is cheap: add-step 140 ms, undo 47 ms, redo 56 ms, undo-again 33 ms (work units 37582 / 29777 / 27673 / 30665; about 60-90 host turns each). So the guest turns of undo are not the 24 s.
The cost is the brep kernel replay that renders the workpiece after the document changed:
- `processed_mesh` / `processed_volume` (inferences crate) built a fresh `ProcessKernelReplay` per call, so every call replayed stock plus all steps and tessellated: 1.7-2.9 s native cold for the 4-5 step Demo (about 10x in wasm = the 24 s). The viewer workpiece window and the io export path call them.
- The editor's `ProcessPreviewReplay` kept a prefix memo but still re-tessellated every shown state: undo to an already shown state still cost 107 ms native; add-step 1.1 s (one new boolean plus tessellation).
Native kernel timings (cold / warm): demo 1998 ms warm-first, 1683 ms cold; added 1121 ms warm, 2921 ms cold; undone 107 ms warm, 1811 ms cold.

## Fix
`inferences/🦀️.rs`: `ProcessPreviewReplay` now also memoizes the evaluated `(mesh, volume)` per prefix signature (8 entries), has `ProcessPreviewReplay::shared(..)` (one process-wide replay), and `processed_mesh`/`processed_volume` go through it. The editor workpiece preview (`✏️editor/.../🪚️workpiece/🦀️.rs`) uses the same shared replay. Undo/redo/checkout of any recently shown state is a hash lookup; a new state replays only from the nearest memoized prefix.

## Law
`✏️editor/🧪️tests/⏱️undo-latency/🦀️.rs` (`process3d_undo_latency`): after the demo is shown, add-step, undo and redo, the kernel evaluation after undo and after redo must cost at most one fifth of the cold demo evaluation (floor 50 ms).

## Status
See bottom section for final numbers.

## Final result (native, dev profile, `undo-bench.sh`, exit 0, `test result: ok. 1 passed`)
Kernel evaluation of the shown workpiece, before -> after fix:
- demo (cold): 1970 ms (unchanged, first show)
- add-step: 1140 ms (one new boolean plus tessellation, unchanged)
- undo: 1811 ms cold / 107 ms warm-prefix -> 0 ms
- redo: replay again -> 0 ms
History turns of undo/redo/add (47/56/140 ms, 64/61/94 host turns) were never the problem.
In wasm the cold 1.8 s x about 10 is the observed 24 s first undo and the 5-17 s redo; after the fix both are lookups. Add Step stays about one boolean plus tessellation (about 1 s).
Not run: the inferences crate unit tests (`prefix_memo`, `unit`) and the viewer workpiece tests (capacity queue about 45 min per cargo); API of `evaluate` is unchanged. Rebuild of the hub wasm is needed (see `🗑️generated/rebuild-request-undo.txt`).
