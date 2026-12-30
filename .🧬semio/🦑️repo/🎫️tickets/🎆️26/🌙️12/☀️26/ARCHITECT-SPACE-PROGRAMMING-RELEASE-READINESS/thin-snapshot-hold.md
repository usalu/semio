# Exact managed snapshot temporary hold

The existing scoped owner is `withExistingCheckoutSnapshotV1(workspace, sourceRoot, signal, body)` in `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts:941`. The shipped snapshot CLI exposes capture, verify, forget and prune, but no hold command (`📜️script.ts`). A lightweight ticket TypeScript wrapper may import the existing owner and execute through `repo tools exec --light bun -- run <ticket>/hold-4d57.ts`.

Inside the wrapper use workspace `/Users/ueli/Documents/semio`, root `/Users/ueli/.l/3f08/c/4d57e3d48165`, and an AbortController signal. In the callback first require `snapshot.digest === "4d57e3d48165ad45943aca5defc994e29fcdd80a9a13d8d6c5b19faa693a9c01"`; fail without announcing success if unequal. Only then print a flushed ready record containing the digest and await an explicit SIGINT or SIGTERM handler that resolves a promise. Return from the callback for normal release; do not terminate the wrapper before the successor has logged its own acquired/verified snapshot. The callback has to stay alive; an invocation that merely calls and returns has already released custody.

The owner checks the precise managed checkout location, physical directory and receipt, streams/hashes the issued rows ledger, registers a unique process-scoped holder while holding the generation's shared lease, and removes that exact holder in `finally` (lines 910–945). This checks receipt/ledger identity, not all source bytes; the subsequent descriptor's normal source validation remains required. Successful ready means this wrapper has acquired the owner scope, not that any compiler or browser output is valid. A hard-killed process cannot run `finally`, but cleanup classifies holders by process liveness, so a dead process is not permanent protection. A surviving wrapper is required; external supervisor termination or timeout loses protection.

A minimal callback shape, leaving the await active until signalled:

```ts
import { withExistingCheckoutSnapshotV1 } from "<absolute workspace>/🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
const controller = new AbortController();
await withExistingCheckoutSnapshotV1(workspace, sourceRoot, controller.signal, async snapshot => {
  if (snapshot.digest !== expectedDigest) throw Error("Unexpected snapshot digest");
  console.log(JSON.stringify({ held: snapshot.root, digest: snapshot.digest }));
  await new Promise<void>(resolve => {
    process.once("SIGINT", resolve);
    process.once("SIGTERM", resolve);
  });
});
```

The handler resolves the body instead of aborting its signal, so normal exit traverses the owner's cleanup. For a robust wrapper register handlers before announcing ready, and handle an early signal without losing it. Exact root, digest and workspace should be constants or strictly parsed inputs. This note is a reviewed invocation shape, not an executed wrapper: no hold was started, and no new API or source change is needed.

The scoped wrapper `hold-4d57.ts` later acquired the exact generation (receipt 20261228T204853503Z-51602-z1ds4p, owned child PID 51690). It releases its independent hold after successful managed native completion, a ticket-local `🗑️generated/hold-4d57.release` signal, process cancellation or a four-hour expiry. If the optimizer size guard refuses, continue with the same-cut proof-only managed retry, then signal this holder after the retry has acquired its own verified snapshot. The current native driver keeps its own claim throughout its work.
