import {AsyncLocalStorage} from "node:async_hooks";
import type { ScriptServiceCapacityV1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

/** 🛎️ Serializes every admitted activity against the original root service grant. The port is called in the async context the owner was made in: activity also ends and begins in events of streams that were opened outside the root's capacity frame (the client's input), where the port would refuse as not live.
 * @see ./🧪️tests/serving.test.ts */
export function createMcpServingCapacityV1(port: ScriptServiceCapacityV1 | undefined) {
  let active = 0;
  let live = 0;
  let warm = false;
  let reduced = false;
  let closed = false;
  let failure: { error: unknown } | undefined;
  let tail = Promise.resolve();
  let drained = () => {};
  const owned = AsyncLocalStorage.snapshot();

  const serial = <T>(body: () => Promise<T>): Promise<T> => {
    const next = tail.then(body);
    tail = next.then(() => {}, () => {});
    return next;
  };
  const idle = () => serial(async () => {
    if (closed || failure || active > 0 || (!warm && live === 0) || reduced || !port) return;
    try { reduced = await owned(() => port.serve()); }
    catch (error) { failure = { error }; }
  });
  const requireOpen = () => {
    if (closed) throw Error("MCP capacity owner is closed");
    if (failure) throw failure.error;
  };
  const begin = async (signal: AbortSignal): Promise<() => void> => {
    requireOpen();
    active++;
    let ended = false;
    const end = () => {
      if (ended) return;
      ended = true;
      active--;
      if (active === 0) drained();
      void idle();
    };
    try {
      await serial(async () => {
        signal.throwIfAborted();
        requireOpen();
        if (reduced && port) {
          if (!await owned(() => port.rebuild(signal))) throw Error("MCP capacity could not be rebooked");
          reduced = false;
        }
        signal.throwIfAborted();
      });
      return end;
    } catch (error) {
      end();
      throw error;
    }
  };
  return Object.freeze({
    begin,
    standby: () => {
      if (closed) return;
      warm = true;
      void idle();
    },
    warmReady: () => {
      if (closed) return;
      warm = true;
      void idle();
    },
    ready: () => {
      if (closed) return;
      live++;
      void idle();
    },
    settled: () => { live = Math.max(0, live - 1); },
    close: async () => {
      closed = true;
      if (active > 0) await new Promise<void>(resolve => { drained = resolve; });
      await tail;
      if (failure) throw failure.error;
    },
  });
}

/** 🪶️ Releases the root reservation while an independently admitted preparation stage waits or runs. */
export async function withMcpPreparationCapacityV1<T>(owner: ReturnType<typeof createMcpServingCapacityV1> | undefined, signal: AbortSignal, work: (stage: <R>(run: () => Promise<R>) => Promise<R>) => Promise<T>): Promise<T> {
  let end = owner ? await owner.begin(signal) : undefined;
  const stage = async <R>(run: () => Promise<R>): Promise<R> => {
    signal.throwIfAborted();
    owner?.standby();
    end?.();
    end = undefined;
    try { const result = await run(); signal.throwIfAborted(); return result; }
    finally { if (owner && !signal.aborted) end = await owner.begin(signal); }
  };
  try { return await work(stage); }
  finally { end?.(); }
}
