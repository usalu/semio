/** 🚚️ The pets come after the page: they wait for the load of the page and then for a main thread that stayed free of long tasks, and come at the latest after the deadline; a browser that reports no long tasks lets them come at once, and a call that was cancelled never runs.
 *
 * @see ../../🎯️targets/⚛️react/🔨️modules/🐾️pets/🟦️.tsx — `whenIdle`
 * @see https://developer.mozilla.org/en-US/docs/Web/API/PerformanceLongTaskTiming
 */
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { PETS_IDLE_TIMEOUT_MS, PETS_QUIET_MS, whenIdle } from "../../🎯️targets/⚛️react/🔨️modules/🐾️pets/🟦️.tsx";

interface Task {
  readonly startTime: number;
  readonly duration: number;
}

function fakeView(options: { readonly readyState?: string; readonly observer?: boolean } = {}) {
  const origin = Date.now();
  const tasks: Task[] = [];
  const listeners = new Map<string, () => void>();
  class FakeObserver {
    observe(): void {}
    takeRecords(): Task[] {
      return tasks.splice(0);
    }
    disconnect(): void {}
  }
  const view = {
    document: { readyState: options.readyState ?? "complete" },
    performance: { now: () => Date.now() - origin },
    PerformanceObserver: options.observer === false ? undefined : FakeObserver,
    addEventListener: (name: string, listener: () => void) => void listeners.set(name, listener),
    removeEventListener: (name: string) => void listeners.delete(name),
  };
  return { view: view as never, tasks, listeners };
}

beforeEach(() => void vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout", "Date"] }));
afterEach(() => void vi.useRealTimers());

describe("the pets come after the page", () => {
  it("come at once where the browser reports no long tasks", () => {
    const run = vi.fn();
    whenIdle(run, fakeView({ observer: false }).view);
    expect(run).toHaveBeenCalledTimes(1);
  });

  it("wait for the load of the page, and only then for a quiet main thread", () => {
    const run = vi.fn();
    const { view, listeners } = fakeView({ readyState: "loading" });
    whenIdle(run, view);
    vi.advanceTimersByTime(PETS_IDLE_TIMEOUT_MS * 2);
    expect(run).not.toHaveBeenCalled();
    vi.setSystemTime(Date.now());
    listeners.get("load")?.();
    expect(run).toHaveBeenCalledTimes(1);
  });

  it("wait until the main thread was free of long tasks for the quiet window", () => {
    const run = vi.fn();
    const { view, tasks } = fakeView();
    tasks.push({ startTime: 100, duration: 400 });
    vi.advanceTimersByTime(300);
    whenIdle(run, view);
    expect(run).not.toHaveBeenCalled();
    vi.advanceTimersByTime(500 + PETS_QUIET_MS - 300 - 1);
    expect(run).not.toHaveBeenCalled();
    vi.advanceTimersByTime(PETS_QUIET_MS);
    expect(run).toHaveBeenCalledTimes(1);
  });

  it("come at the deadline although the main thread never calms down", () => {
    const run = vi.fn();
    const { view, tasks } = fakeView();
    const busy = setInterval(() => tasks.push({ startTime: Date.now(), duration: 1 }), 100);
    vi.advanceTimersByTime(PETS_IDLE_TIMEOUT_MS - 1);
    expect(run).not.toHaveBeenCalled();
    whenIdle(run, view);
    vi.advanceTimersByTime(PETS_IDLE_TIMEOUT_MS + PETS_QUIET_MS);
    clearInterval(busy);
    expect(run).toHaveBeenCalledTimes(1);
  });

  it("never run once cancelled", () => {
    const run = vi.fn();
    const { view, tasks } = fakeView();
    tasks.push({ startTime: 0, duration: 10 });
    const cancel = whenIdle(run, view);
    cancel();
    vi.advanceTimersByTime(PETS_IDLE_TIMEOUT_MS * 2);
    expect(run).not.toHaveBeenCalled();
  });
});
