/** 🔋️ The device-power verdict: the shared vectors judge the pure rule, and the watch marks the document from the signals of a fake window and the frames it is driven with; a slow cold load never lowers a capable device, sustained jank does, and a janky device recovers.
 *
 * @see ../../🧫️fixtures/🔋️device-power/🔣️.json
 */

import { describe, expect, it } from "vitest";
import { JANK_LOW_MS, JANK_RECOVER_MS, POWER_SETTLE_MS, POWER_STREAK, POWER_WINDOW_MS, currentDevicePower, devicePower, frameP90, subscribeDevicePower, watchDevicePower, windowVerdict, type PowerSignals } from "../../🎯️targets/⚛️react/🔨️modules/🔋️power/🟦️.ts";
import fixture from "../../🧫️fixtures/🔋️device-power/🔣️.json";

function fakeWindow(signals: PowerSignals) {
  const dataset: Record<string, string> = {};
  let callback: ((time: number) => void) | undefined;
  const view = {
    document: { documentElement: { dataset } },
    matchMedia: (query: string) => ({ matches: query.includes("transparency") ? signals.reducedTransparency === true : signals.reducedData === true }),
    navigator: { deviceMemory: signals.memory, hardwareConcurrency: signals.cores, connection: { saveData: signals.saveData, effectiveType: signals.connection } },
    requestAnimationFrame: (next: (time: number) => void) => {
      callback = next;
      return 1;
    },
    cancelAnimationFrame: () => {
      callback = undefined;
    },
  };
  const run = (from: number, until: number, step: number): number => {
    let time = from;
    for (; time <= until && callback !== undefined; time += step) callback(time);
    return time;
  };
  return { view: view as never, dataset, run };
}

describe("device power", () => {
  it("keeps the limits of the shared vectors", () => {
    expect([JANK_LOW_MS, JANK_RECOVER_MS, POWER_SETTLE_MS, POWER_WINDOW_MS, POWER_STREAK]).toEqual([fixture.limits.jankLowMs, fixture.limits.jankRecoverMs, fixture.limits.settleMs, fixture.limits.windowMs, fixture.limits.streak]);
  });

  it.each(fixture.verdicts)("judges $name", ({ signals, power }) => {
    expect(devicePower(signals)).toBe(power);
  });

  it.each(fixture.watches)("marks the document: $name", ({ signals, frames, final, marked }) => {
    const { view, dataset, run } = fakeWindow(signals);
    const stop = watchDevicePower(view);
    run(frames.from, frames.from + frames.step * frames.count, frames.step);
    expect(currentDevicePower()).toBe(final);
    expect(dataset.devicePower).toBe(marked);
    stop();
  });

  it("takes the 90th percentile and holds a verdict between its limits", () => {
    expect(frameP90([])).toBe(0);
    expect(frameP90([16, 16, 16, 16, 16, 16, 16, 16, 16, 90])).toBe(16);
    expect(frameP90([16, 16, 16, 16, 16, 16, 16, 16, 90, 90])).toBe(90);
    expect(windowVerdict("normal", 30)).toBe("normal");
    expect(windowVerdict("low", 30)).toBe("low");
    expect(windowVerdict("normal", 40)).toBe("low");
    expect(windowVerdict("low", 25)).toBe("normal");
  });

  it("keeps a fast device normal though one cold load blocked the main thread for over a second", () => {
    const { view, dataset, run } = fakeWindow({ memory: 8, cores: 12 });
    const stop = watchDevicePower(view);
    const end = run(0, POWER_SETTLE_MS - 1, 16);
    expect(currentDevicePower()).toBe("normal");
    run(end + 1070, end + 1070 + 20_000, 16);
    expect(currentDevicePower()).toBe("normal");
    expect(dataset.devicePower).toBe("normal");
    stop();
  });

  it("ignores a janky load before the settle time", () => {
    const { view, run } = fakeWindow({ memory: 8, cores: 12 });
    const stop = watchDevicePower(view);
    run(0, POWER_SETTLE_MS - 1, 100);
    expect(currentDevicePower()).toBe("normal");
    stop();
  });

  it("lowers a device only by sustained jank, and lets it recover", () => {
    const seen: string[] = [];
    const end = subscribeDevicePower(() => seen.push(currentDevicePower()));
    const { view, dataset, run } = fakeWindow({ memory: 8, cores: 12 });
    const stop = watchDevicePower(view);
    let time = run(POWER_SETTLE_MS, POWER_SETTLE_MS + POWER_WINDOW_MS, 80);
    expect(currentDevicePower()).toBe("normal");
    time = run(time, time + POWER_WINDOW_MS * 3, 80);
    expect(currentDevicePower()).toBe("low");
    expect(dataset.devicePower).toBe("low");
    time = run(time, time + POWER_WINDOW_MS * 4, 16);
    expect(currentDevicePower()).toBe("normal");
    expect(dataset.devicePower).toBe("normal");
    expect(seen).toEqual(["low", "normal"]);
    stop();
    end();
  });

  it("lets a weak device stay low whatever its frames do", () => {
    const { view, run } = fakeWindow({ memory: 8, cores: 2 });
    const stop = watchDevicePower(view);
    run(POWER_SETTLE_MS, POWER_SETTLE_MS + 30_000, 16);
    expect(currentDevicePower()).toBe("low");
    stop();
  });
});
