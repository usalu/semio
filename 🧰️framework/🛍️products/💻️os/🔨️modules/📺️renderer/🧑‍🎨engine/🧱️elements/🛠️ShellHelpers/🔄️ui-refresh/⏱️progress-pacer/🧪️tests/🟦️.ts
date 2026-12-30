// @vitest-environment node
import throttle from "lodash/throttle";
import { afterEach, describe, expect, it, vi } from "vitest";
import fixture from "../🧫️fixtures/🔣️.json" with { type: "json" };
import { createProgressRefreshPacerV1 } from "../🟦️.ts";

const merge = (owed: string[], next: string[]): string[] => [...new Set([...owed, ...next])];

/** 🎬️ Plays one fixture case on fake time and returns what was applied and when. */
async function play(item: (typeof fixture.cases)[number]): Promise<unknown[]> {
  vi.useFakeTimers({ now: 0 });
  const applied: unknown[] = [];
  const pacer = createProgressRefreshPacerV1<string[]>({
    apply: (scope) => (applied.push([Date.now(), scope]), new Promise((resolve) => setTimeout(resolve, item.duration))),
    merge,
    now: () => Date.now(),
  });
  let at = 0;
  for (const [time, scope] of item.requests as [number, string[]][]) {
    await vi.advanceTimersByTimeAsync(time - at);
    at = time;
    pacer.request(scope);
  }
  await vi.advanceTimersByTimeAsync(2000);
  return applied;
}

describe("progress refresh pacer", () => {
  afterEach(() => void vi.useRealTimers());

  it.each(fixture.cases)("$name", async (item) => expect(await play(item)).toEqual(item.applied));

  it("keeps the same leading and trailing edges as lodash throttle when refreshes are quick", async () => {
    const burst = fixture.cases[1]!;
    vi.useFakeTimers({ now: 0 });
    const times: number[] = [];
    const reference = throttle(() => times.push(Date.now()), 100);
    let at = 0;
    for (const [time] of burst.requests as [number, string[]][]) {
      await vi.advanceTimersByTimeAsync(time - at);
      at = time;
      reference();
    }
    await vi.advanceTimersByTimeAsync(2000);
    expect((await play(burst)).map((row) => (row as [number])[0])).toEqual(times);
  });

  it("applies the owed scope on disposal and nothing after it", async () => {
    vi.useFakeTimers({ now: 0 });
    const applied: string[][] = [];
    const pacer = createProgressRefreshPacerV1<string[]>({ apply: async (scope) => void applied.push(scope), merge, now: () => Date.now() });
    pacer.request(["a"]);
    await vi.advanceTimersByTimeAsync(1);
    pacer.request(["b"]);
    pacer.dispose();
    pacer.request(["c"]);
    await vi.advanceTimersByTimeAsync(2000);
    expect(applied).toEqual([["a"], ["b"]]);
  });
});
