/** 🫀️ Bounds each descriptor read by its own progress and the shared plugin-load policy. */
import { pluginLoadRemainingMs, PLUGIN_LOAD_CEILING_MS, PLUGIN_LOAD_IDLE_TIMEOUT_MS } from "../../🔌️PluginRuntime/🫀️load-progress/🟦️.ts";

type Clock = Readonly<{ now(): number; set(run: () => void, delay: number): unknown; clear(id: unknown): void }>;
const systemClock: Clock = { now: () => performance.now(), set: (run, delay) => setTimeout(run, delay), clear: id => clearTimeout(id as ReturnType<typeof setTimeout>) };

/** 🛑️ Withdraws a stalled read, a read past its ceiling, or one whose caller cancelled. */
export async function withDescriptorLivenessV1<T>(run: (signal: AbortSignal, progress: () => void) => Promise<T>, outer?: AbortSignal, options: Readonly<{ clock?: Clock; idleMs?: number; ceilingMs?: number }> = {}): Promise<T> {
  outer?.throwIfAborted();
  const clock = options.clock ?? systemClock, idle = options.idleMs ?? PLUGIN_LOAD_IDLE_TIMEOUT_MS, ceiling = options.ceilingMs ?? PLUGIN_LOAD_CEILING_MS;
  const started = clock.now(); let last = started, timer: unknown;
  const controller = new AbortController(), signal = outer ? AbortSignal.any([outer, controller.signal]) : controller.signal;
  let interrupted: (() => void) | undefined;
  const stopped = new Promise<never>((_, reject) => { interrupted = () => reject(signal.reason); signal.addEventListener("abort", interrupted, { once: true }); });
  const check = () => {
    const now = clock.now(), remaining = pluginLoadRemainingMs(started, last, now, idle, ceiling);
    if (remaining > 0) timer = clock.set(check, remaining);
    else controller.abort(new Error(now - started >= ceiling ? "descriptor ceiling exceeded" : "descriptor idle timeout"));
  };
  check();
  try {
    signal.throwIfAborted();
    const result = await Promise.race([run(signal, () => { last = clock.now(); }), stopped]);
    signal.throwIfAborted();
    return result;
  } finally { if (timer !== undefined) clock.clear(timer); if (interrupted) signal.removeEventListener("abort", interrupted); }
}
