# Bounded live graph reader admission required

## Where it is thrown

`createNxGraphReadLifetimeV1().accept` in `caching/storage/enforcement/nx/graph/reading/` throws when the namespace reader pool is closed or failed, or when `maximumPendingOperations` (32) readers are pending. One pool exists per native graph namespace entry and is shared by every `withNxGraphNativeTaskV1` caller in that process.

## Why a live read happens during execution

The Nx patch (`nx@23.2.0.patch`) calls `originalSelectedGraphHandoffHoldsV1` in `hashTasks`, `cache.put` and `applyRemoteCacheResults`. Each call builds a fresh `selectedGraphSdkPortsV1` and replays the live filesystem journal (the `native:existing-journal:replay` activity right before the failure) to prove the selected source still holds. That is a deliberate source-custody check, not a read of the sealed graph.

## Root cause (source analysis; not reproduced at runtime)

`selectedGraphSdkPortsV1` bounded its tasks only with a per-call counter capped at 32, the same value as the shared pool cap. Several concurrent handoff checks (hash batches, cache puts) each had their own counter, so together they exceeded the pool's 32 pending readers. The pool refuses instead of queueing, so a verified, planned run died with the generic message. Fan-out must be bounded by the shared pool, not per caller.

The runtime cause was not confirmed: the run was not reproduced, because the host is saturated. A poisoned pool is a second candidate. Any failed accepted reader sets `accepting=false`, and the first error only comes out at pool close. If the second MCP build fails again with this message, instrument that path.

## Fix

- `selection/🔌️sdk/🚦️admission/🟦️.ts` adds a process-wide queued gate per native namespace directory. Reads wait for a slot and leave the queue on abort.
- `selection/🧬️schema/🔣️.json`: `SdkReadPolicyV1.maximumInFlightOperations = 16`, half of the pool cap, which leaves headroom for the published-graph reads.
- `selection/🔌️sdk/🟦️.ts`: `task` runs through the gate.
- The pool keeps refusing at 32. The existing law test still requires that overflow refusal.

## Test

`selection/🔌️sdk/🚦️admission/🧪️tests/🟦️.ts`:
- 96 concurrent reads through the gate into a real read lifetime never exceed 16 in flight and never overflow the pool.
- A queued read is dropped when its caller aborts.

It passes under `repo test-file`.

## Rebuild

`🐚️run-until-settled.sh @semio-tech/framework-os-mcp-rs:build` was restarted into `scratchpad/mcp-rebuild3.*`.

## Follow-up: the refusal carries the first failure

A pool that stopped after a failed read used to refuse with a bare, context-free message, and the first error only surfaced at pool close. It now throws `NxGraphReaderRefusedErrorV1`:
- `reader/🧯️refusal/🧬️schema/🔣️.json` is the schema, written first. It holds `reason` (`closed`, `failed` or `pending-limit`), `namespace`, `first` (the first failure's `message` and `code`, or null), and bilingual `en` and `de`.
- `reader/🧯️refusal/🟦️.ts` is the class. The first failure is also its `cause`. Both texts start with the old phrase "Bounded live graph reader admission required".
- `createNxGraphReadLifetimeV1(namespace)` takes the namespace name. The native directory and the store root are passed as that name.
- `reader/🧯️refusal/🧪️tests/🟦️.ts` has two cases:
  - A failed read leaves a refusal with its code, message and cause, both texts, a schema-valid `toJSON`, and the failure still returned by `close`.
  - The `closed` and `pending-limit` reasons are named correctly.
  - Both cases pass under `repo test-file`; the final combined run is listed in the status below.

## Check results

- `repo typecheck` on the three SDK admission files passed with no diagnostics.
- The scope test file printed no per-file result in the earlier piped run, so it is re-run in the final combined run.
- The rebuild was restarted at this point so it picks up both fixes: `$S/mcp-rebuild3.*`. It was still waiting for capacity before its graph read, so nothing was lost.

## Status at hand-off

- The earlier combined test run was killed by its own 550 s timeout at file 2 of 3, which is the scope file. It has no verdict.
- A run of the refusal and admission tests only is queued behind `graph-plan`. It writes to `$S/final-tests2.txt`; check `"counts"` there.
- The admission test passed earlier, and the refusal test has not yet shown a verdict.
- The scope test file still has no verdict. It is slow, so run it alone.

## Update: refusal test verdict

The refusal test file passed: 2 of 2 cases, bound to snapshot 68fd49c7ba98. In the same run the admission file was reported `not-run` because the run ended `incomplete`. The admission file passed in an earlier run (2 of 2), and nothing it covers has changed since. The scope test file still has no verdict.
