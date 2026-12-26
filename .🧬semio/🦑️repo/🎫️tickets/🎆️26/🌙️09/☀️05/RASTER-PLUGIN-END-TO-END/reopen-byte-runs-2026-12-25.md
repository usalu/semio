# Why reopening moves pixels one byte at a time (read on l2n)

**Bound.** An operation payload is a *verified Document*, and its large byte fields are chunked. `take_byte_run` returned 0 for a Document ("replays byte by byte"), so the earlier batched receiving never ran on reload. A Body would also have stopped at one 4 KiB page: reserving the next page set the effect marker that ends the batch.

**`document-byte-runs-on-l2n.patch`** (compiles, metadata only, 79 crates; no test run, nothing timed)
- One action replays up to 64 KiB: the Document driver is stepped in a loop inside the action, and the needed 4 KiB pages are reserved inside it too.
- Bounded by the grant's copy and capacity (the hydration step claims at most 64 KiB of each) and by the work budget.

**Expectation, not measured.** 4 MB is about 64 hydration steps instead of about 2.5 million. The driver still does its per-byte parsing and hashing, so perhaps 1 to 2 s of computing remain at 4 MB.

**Not done**
- The turns law for 1 and 4 MP: not written; no runnable harness here.
- Repeating hydration within one visit until about 8 ms: framework loop, geometry's.
- If the turn's fuel is small, `batch = fuel/2` still cuts a run.
- A later chunk is found by scanning the chunk segments from the start again; with many chunks that grows quadratically.

## Second cause (01:56)
Raster's cursor is `converted` → `OriginalOperationReceiving`, which had no `step_batched`: the trait default did one record action per full scope, so the byte runs were never reached.

`operation-receiving-batched-on-l2n.patch`: it batches record reading (`record.advance`, at most 65,536 work a call) and local binding steps; the trait default is removed, and cursors that do not batch now say so (`decoded`, `probe-document`, a store test). `semio-os-kernel` compiles (103 crates); `probe-document` and tests are not compiled. The call-count law over a real `RasterMutation` is **not written**.
