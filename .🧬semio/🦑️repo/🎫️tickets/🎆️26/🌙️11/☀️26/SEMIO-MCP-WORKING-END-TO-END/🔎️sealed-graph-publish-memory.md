# Sealed Graph Publish Memory: Why the Last Step Killed the Read

## Stage and code

- Stage id `exchange-publish` ("publishing the sealed graph to the fleet"), declared in `build/🧠️memory/📋️slice-report/🧬️schema/🔣️.json`.
- It wraps `publishSelectedGenerationV1` in `build/🕸️graph/📥️load/🤝️selected-exchange/🟦️.ts`, called from `loadSelectedThroughFleetV1` in `.../🔌️attempt/🟦️.ts`, inside the slice worker, right after the attempt sealed the graph.

## Root cause

- The publication already streams (`🌊️streamed`, about 1.2 GB added on the worker-size fixture, 2.6 GB on real rows), so no whole-graph `JSON.stringify` remains there.
- The 9840 MB is the whole worker, not the publication: the worker still holds the attempt result, the admission fact memo and the read caches (it had already been cut at 3754, 6659 and 7602 MB). `sealedOf` then decodes every authority row a second time and the stream adds its own peak on top. The sum crossed the 6553 MB plan limit.
- The publish had no memory bound of its own. The slice pool's plan guard (`👷️slice-pool/🟨️.mjs`, `judge`) judged the tree and rejected the load with `plan-memory`. The error unwound the worker and the read, so the whole result of the last step was lost although the sealed graph and receipt were already on disk.
- Second flaw: `.catch` in `loadSelectedThroughFleetV1` threw when the invocation signal was aborted even though the read was done and sealed.

## Fix

- New `🛡️publish-bound/🟦️.ts`: `publishBoundV1` bounds the publication at `publishCeilingBasisPoints` (85%) of the plan ceiling the pool hands the worker in `SEMIO_GRAPH_PLAN_CEILING_MB`. It refuses to start when the resident size is already at the bound (`room()`), samples the resident size every 200 ms once armed, and aborts a signal that stops the decode (`check`) and the stream.
- `streamSelectedDocumentsV1` and `publishSelectedGenerationV1` take an `AbortSignal`, destroy the brotli stream on abort and put no further blob; `selectedGenerationV1` takes `publishSignal`.
- `loadSelectedThroughFleetV1`: a skipped or bound-cancelled publication says `not-published` (bilingual reason), returns the local result and leaves the sealed graph and receipt in the store. An abort after the read no longer discards the result (an abort before it still throws).
- Schema: Policy got `publishCeilingBasisPoints`, `publishSampleMilliseconds`, `publishCheckMilliseconds`, plus the language-agnostic `PublishBoundCases` (6 cases).

## Reuse and retry

- A re-run reaches the receipt path of `loadBuildGraphAttemptV1` (`cachedReceipt`, facts hold, graph digest equal), which serves the sealed graph without inference. `loadSelectedThroughFleetV1` then offers it to the fleet again from a fresh worker with a small resident size. The retry is therefore the next run itself; no background daemon was added. Verified by tests with a fake fleet and by reading the code; not verified on the real tree (no `repo run` was started).

## Tests (`repo test-file`)

- `🛡️publish-bound/🧪️tests/🟦️.ts`: 3 pass (schema cases, abort, unarmed or unbound).
- `🧪️tests/🔌️attempt/🟦️.ts`: 7 pass, 4 new: skipped above the bound and served and republished by the next run, bound reached while publishing, fleet throwing, abort after versus before the read.
- `🌊️streamed/🧪️tests/🟦️.ts`: 4 pass (new abort test, the 900 s peak law still passes).
- `🧪️tests/🟦️.ts` 26 pass, `🫀️idle-claim` 3 pass.
- `🧪️tests/🔗️wiring/🟦️.ts`: 1 failure, unrelated: a source-text assertion on `🕸️graph/📥️load/🟦️.ts` (`const suffix=owner.name+...`) that another edit of that file broke.

## Open

- The 85% bound makes a worker that already sits above it skip the fleet publish; the fleet then waits for a later, leaner run. If the fleet head must always be published, the next step is to publish from a separate child process reading the sealed files by path (the admission memo lives only in process memory today and would have to be persisted first).
