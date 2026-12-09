# Lease Order Violations on Raster Artifacts (2026-12-08)

## Finding

`repo leases status` lists 10 "recent" out-of-order records: an artifact lease (rank 6: `modules/.c|.r/🖨️raster`, `component-models/...`, `artifact-scratch-private:`, `artifact-capture:`) requested while `repo:compiler-writer:` (image, rank 7) was held shared. `--json` shows all of them are historical and `enforced:false` (policy `outOfOrder: observe`). Their newest timestamp is 2026-12-06 00:49 (pids 79526, 57902, 10450). The status was read 2026-12-08 16:58, so nothing has been recorded in about 64 hours.

## Root cause

The old browser stage and model publication ran inside the compiler writer. They took the Preview2 vendor reader, the private scratch, the capture, the destination and the model product (all rank 6) while the shared writer (rank 7) was held, so they acquired in descending rank.

## Fix state

The production code already acquires in ascending rank, so I changed no production code. The earlier fixes are:

- `🔌️plugin/🌐️browser-bundle/🏗️materialization/🚀️commands/🟦️.ts` (`publishComponentBrowserV1`): vendor reader, scratch and sink first. Only assembly and the probe run in a short `withCompilerFiles` stage writer. `artifact.recheck()` and `publishComponentModuleV1` run after the writer is released.
- `🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts`: `captureComponentProductLeaseTaskV1()` is captured before the compiler lane, and `withBrowserLeaseTask` runs in that parent task.
- `🔌️plugin/📦️model/🟦️.ts`: model product scratch and destination run under `options.withProductLeaseTask`. Only the linked-source copy takes a short `withCompilerWorkspaceStageWriteV1`.

No new violations have been recorded since those fixes landed.

## Gap closed: regression test

Nothing guarded this ordering except a static check. I added:

- Two fixture sequences in `🧭️order/🧪️tests/🧫️fixtures/🧩️component-driver/🔣️.json`:
  - `browser-raster-publication-inside-writer` expects 5 out-of-order violations (vendor, scratch, capture, destination, model).
  - `browser-raster-publication-before-writer` expects none.
  - Both are replayed through the product checks and the independent Python oracle (`🐍️.py`).
- A test in `🧩️component-driver/🟦️.ts`:
  - The `withCompilerFiles` callback in `publishComponentBrowserV1` contains no artifact acquisition or publication.
  - Scratch precedes it and `publishComponentModuleV1` follows it.
  - The driver wraps the browser stage in `withProductLeaseTask`, which is captured before the compiler lane.
  - The model's single stage-writer call sits after `withProductLeaseTask(... withRepositoryCacheStoreV1(...,"products"`.
- I also repaired a stale assertion in the same file. The warm-driver test expected `policyControl:store.control}` but the source now has further lane options after it. It now matches `policyControl:store.control,`.

Limit: the test is static plus fixture replay. It does not run the heavy publication stage under an enforced policy.

## Test results

`repo test-file 🧰️framework/🔨️modules/🏃️process/🔒️leases/🧭️order/🧪️tests/🧩️component-driver/🟦️.ts` passed with 27 pass and 0 fail. The first run had 2 failures, both fixed: a wrong relative path in my new test, and the stale warm-driver assertion.

## Promotion

Reinstall is not needed for this change, which is test and fixture only. The installed `repo` binary dates from Dec 4, so a running daemon can only record new violations if it still runs the old driver code, which is not the case since the fixes. The old records will age out of the registry.
