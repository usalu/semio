import type { WgpuPluginHandle } from "../🧾️typed-operations-and-handle/🟦️.ts";
import type { NaturalSourceLaneV1, createNaturalSourceRuntimeV1 } from "../../../../🧱️elements/🔌️PluginRuntime/📚️natural-source/🚪️runtime/🟦️.ts";

type Sender = NonNullable<WgpuPluginHandle["sendNaturalSourceAction"]>;
type LaneOwner = Readonly<{ hold: <T>(instance: number, run: (lane: NaturalSourceLaneV1, signal: AbortSignal, confirmedFailure: () => void) => Promise<T>) => Promise<T> }>;

/** 📤️ Adapts the shared natural-source runtime to an explicitly admitted WGPU lane owner. */
export function createWgpuNaturalSenderV1(owner: LaneOwner, makeRuntime: typeof createNaturalSourceRuntimeV1, yieldTurn: () => Promise<void>, now: () => number): Sender {
  return async (instance, declaration, action, file, control) => {
    control.signal.throwIfAborted();
    const combined = new AbortController();
    const callerAbort = () => combined.abort(control.signal.reason);
    control.signal.addEventListener("abort", callerAbort, { once: true });
    const runtime = makeRuntime({
      openInstance: async () => { throw new Error("natural-source.action-only"); },
      destroyInstance: async () => { throw new Error("natural-source.action-only"); },
      holdLane: <T>(id: number, run: (lane: NaturalSourceLaneV1) => Promise<T>) => owner.hold(id, async (lane, retired, confirmedFailure) => {
        const retireAbort = () => combined.abort(retired.reason);
        if (retired.aborted) retireAbort();
        else retired.addEventListener("abort", retireAbort, { once: true });
        let portFailed = false;
        const monitored: NaturalSourceLaneV1 = {
          seq: lane.seq,
          watch: lane.watch && (observe => {
            try { const stop = lane.watch!(observe); return () => { try { stop(); } catch (error) { portFailed = true; throw error; } }; }
            catch (error) { portFailed = true; throw error; }
          }),
          turn: async (events, page) => { try { return await lane.turn(events, page); } catch (error) { portFailed = true; throw error; } },
          settle: async (turns, acknowledgements) => { try { await lane.settle(turns, acknowledgements); } catch (error) { portFailed = true; throw error; } },
        };
        try { combined.signal.throwIfAborted(); return await run(monitored); }
        catch (error) {
          if (!portFailed && combined.signal.aborted && error === combined.signal.reason) confirmedFailure();
          throw error;
        } finally { retired.removeEventListener("abort", retireAbort); }
      }),
      yieldTurn, now,
    });
    try {
      if (control.signal.aborted) callerAbort();
      await runtime.sendNaturalSourceAction(instance, declaration, action, file, { ...control, signal: combined.signal });
    } finally { control.signal.removeEventListener("abort", callerAbort); }
  };
}
