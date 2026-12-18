/** 🔋️ How much a device can afford: the quiz marks the document `data-device-power="low"` when the device itself reports little memory, few cores, a data saver, reduced transparency or a slow link, or when its frames prove slow for a sustained while of interaction, and `normal` otherwise. Glass blur and the pets, which cost most on weak hardware, step back under `low` until the learner asks for them (the pets) or never (the blur, which the styles replace by the opaque level surface). The load and parse window never counts, one slow window does not either: a verdict by frames needs {@link POWER_STREAK} consecutive windows beyond its limit, and a device that was judged slow recovers to `normal` by as many calm windows. The device's own signals never recover; a learner's explicit choice of the pets still wins over the verdict.
 *
 * @see ../../../../🧫️fixtures/🔋️device-power/🔣️.json — the shared vectors
 * @see https://developer.mozilla.org/en-US/docs/Web/API/Navigator/deviceMemory
 * @see https://developer.mozilla.org/en-US/docs/Web/API/NetworkInformation/saveData
 * @see https://developer.mozilla.org/en-US/docs/Web/CSS/@media/prefers-reduced-transparency
 * @see https://developer.mozilla.org/en-US/docs/Web/API/Window/requestAnimationFrame
 */

export type DevicePower = "normal" | "low";

/** 📡️ What the device and the page tell: the memory in GiB, the logical cores, the data saver, reduced-data and reduced-transparency requests, the effective connection type, and the 90th percentile of the frame times in milliseconds over a window of interaction. */
export interface PowerSignals {
  readonly memory?: number;
  readonly cores?: number;
  readonly saveData?: boolean;
  readonly reducedData?: boolean;
  readonly reducedTransparency?: boolean;
  readonly connection?: string;
  readonly frameP90Ms?: number;
}

/** ⏳️ The frame time (90th percentile of a window) from which a device counts as janky: below 25 frames per second. */
export const JANK_LOW_MS = 40;

/** 🌿️ The frame time up to which a janky device counts as recovered: about 40 frames per second. */
export const JANK_RECOVER_MS = 25;

/** ⏱️ The time after the navigation that is never sampled: loading, parsing and compiling are slow on every device once. */
export const POWER_SETTLE_MS = 8000;

/** 🪟️ The length of one sampling window in milliseconds. */
export const POWER_WINDOW_MS = 3000;

/** 🔁️ How many consecutive windows must disagree with the verdict to change it. */
export const POWER_STREAK = 2;

const SLOW_LINKS: ReadonlySet<string> = new Set(["slow-2g", "2g"]);

/** 🧭️ Whether the device's own signals alone make it low: a data saver, a reduced-data or reduced-transparency request, a 2G link, at most 2 GiB or 2 cores, or at most 4 GiB with at most 4 cores. */
export function weakDevice(signals: PowerSignals): boolean {
  const { memory, cores, saveData, reducedData, reducedTransparency, connection } = signals;
  const few = (value: number | undefined, limit: number): boolean => value !== undefined && value <= limit;
  if (saveData === true || reducedData === true || reducedTransparency === true || (connection !== undefined && SLOW_LINKS.has(connection))) return true;
  return few(memory, 2) || few(cores, 2) || (few(memory, 4) && few(cores, 4));
}

/** ⚖️ The verdict of the signals: low for a weak device or frames at {@link JANK_LOW_MS}; normal otherwise and for every signal that is absent. */
export function devicePower(signals: PowerSignals): DevicePower {
  return weakDevice(signals) || (signals.frameP90Ms ?? 0) >= JANK_LOW_MS ? "low" : "normal";
}

/** 📈️ The 90th percentile of frame times. */
export function frameP90(times: readonly number[]): number {
  if (times.length === 0) return 0;
  const sorted = [...times].sort((a, b) => a - b);
  return sorted[Math.min(sorted.length - 1, Math.ceil(sorted.length * 0.9) - 1)]!;
}

/** 🎯️ The verdict a window of frames argues for, given the current one: janky at {@link JANK_LOW_MS}, recovered at {@link JANK_RECOVER_MS}, otherwise unchanged. */
export function windowVerdict(current: DevicePower, p90: number): DevicePower {
  if (p90 >= JANK_LOW_MS) return "low";
  return p90 <= JANK_RECOVER_MS ? "normal" : current;
}

interface Connection {
  readonly saveData?: boolean;
  readonly effectiveType?: string;
}

type PowerView = Pick<Window, "document" | "matchMedia"> & { readonly navigator: Navigator & { readonly deviceMemory?: number; readonly connection?: Connection }; readonly requestAnimationFrame?: (callback: (time: number) => void) => number; readonly cancelAnimationFrame?: (id: number) => void };

/** 📖️ Reads the signals the browser offers without the frame times. */
export function readPowerSignals(view: PowerView = window as unknown as PowerView): PowerSignals {
  const { navigator } = view;
  return {
    memory: navigator.deviceMemory,
    cores: navigator.hardwareConcurrency,
    saveData: navigator.connection?.saveData,
    connection: navigator.connection?.effectiveType,
    reducedData: view.matchMedia?.("(prefers-reduced-data: reduce)").matches,
    reducedTransparency: view.matchMedia?.("(prefers-reduced-transparency: reduce)").matches,
  };
}

let current: DevicePower = "normal";
const listeners = new Set<() => void>();

/** 🔍️ The verdict so far. */
export const currentDevicePower = (): DevicePower => current;

/** 🔔️ Calls `listener` whenever the verdict changes; returns the function that ends the subscription. */
export function subscribeDevicePower(listener: () => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

function settle(view: PowerView, next: DevicePower): void {
  view.document.documentElement.dataset.devicePower = next;
  if (next === current) return;
  current = next;
  for (const listener of listeners) listener();
}

/** 🔭️ Marks the document with the verdict of the device's own signals at once and, unless they already say low, samples the frame times after {@link POWER_SETTLE_MS} in windows of {@link POWER_WINDOW_MS}: {@link POWER_STREAK} windows in a row beyond a limit change the verdict, janky or recovered. Frames after a gap over a second (a hidden page) are dropped. Returns the function that ends the watch. */
export function watchDevicePower(view: PowerView = window as unknown as PowerView): () => void {
  const signals = readPowerSignals(view);
  current = "normal";
  settle(view, devicePower(signals));
  const { requestAnimationFrame: raf, cancelAnimationFrame: cancel } = view;
  if (weakDevice(signals) || raf === undefined) return () => undefined;
  let id = 0;
  let stopped = false;
  let last: number | undefined;
  let windowStart: number | undefined;
  let times: number[] = [];
  let streak = 0;
  const frame = (time: number): void => {
    if (stopped) return;
    id = raf.call(view, frame);
    if (time < POWER_SETTLE_MS) return;
    const delta = last === undefined ? undefined : time - last;
    last = time;
    windowStart ??= time;
    if (delta !== undefined) {
      if (delta > 1000) {
        times = [];
        windowStart = time;
        streak = 0;
        return;
      }
      times.push(delta);
    }
    if (time - windowStart < POWER_WINDOW_MS) return;
    const next = windowVerdict(current, frameP90(times));
    streak = next === current ? 0 : streak + 1;
    if (streak >= POWER_STREAK) {
      settle(view, next);
      streak = 0;
    }
    times = [];
    windowStart = time;
  };
  id = raf.call(view, frame);
  return () => {
    stopped = true;
    cancel?.call(view, id);
  };
}
