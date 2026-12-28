import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { startingCoverV1 } from "../../../🚪️starting-cover/🟦️.ts";

const cover = () => document.querySelector("[data-semio-starting-cover]");
const ways = () => [...(cover()?.querySelectorAll("button") ?? [])].map((button) => button.textContent);
const start = () => {
  const chosen: string[] = [], way = (name: string) => async () => { chosen.push(name); return name === "openPrevious" ? ("noPrevious" as const) : undefined; };
  const end = startingCoverV1({ host: document, words: (word) => word, named: true, previous: way("openPrevious"), save: way("saveStored"), fresh: way("startNew"), cancel: () => {} });
  return { end, chosen };
};

beforeEach(() => vi.useFakeTimers());
afterEach(() => { vi.useRealTimers(); document.body.replaceChildren(); });

describe("a start that takes long to open its drawing", () => {
  it.each([800, 1_400, 3_000])("shows nothing of a start that is done after %i ms", async (took) => {
    const { end } = start();
    await vi.advanceTimersByTimeAsync(took);
    expect(cover()).toBe(null);
    end();
    await vi.advanceTimersByTimeAsync(60_000);
    expect(cover()).toBe(null);
  });
  it("says what it is doing once the start is slow, without ways out yet", async () => {
    const { end } = start();
    await vi.advanceTimersByTimeAsync(6_000);
    expect([cover()?.textContent, ways()]).toEqual(["openingNamedcancelOpening", ["cancelOpening"]]);
    end();
    expect(cover()).toBe(null);
  });
  it("offers three ways out after twenty seconds, none of which needs a program", async () => {
    const { chosen } = start();
    await vi.advanceTimersByTimeAsync(25_000);
    expect(ways()).toEqual(["cancelOpening", "openPrevious", "saveStored", "startNew"]);
    for (const button of cover()!.querySelectorAll("button:not([data-semio-starting-cancel])")) { (button as HTMLButtonElement).click(); await vi.advanceTimersByTimeAsync(0); }
    expect(chosen).toEqual(["openPrevious", "saveStored", "startNew"]);
    expect(cover()!.querySelector("p")!.textContent).toBe("noPrevious");
    expect([...cover()!.querySelectorAll("button")].at(-1)!.nextElementSibling!.textContent).toBe("keptInList");
  });
  it("reports progress and requests cancellation once while preserving stored recovery", async () => {
    const cancel = vi.fn(), chosen: string[] = [];
    const end = startingCoverV1({ host: document, words: (word) => word, named: false, previous: async () => { chosen.push("previous"); }, save: async () => { chosen.push("save"); }, fresh: async () => { chosen.push("fresh"); }, cancel });
    end.progress({ completed: 2, total: 5 });
    await vi.advanceTimersByTimeAsync(4_000);
    const bar = cover()!.querySelector("progress")!;
    expect([bar.value, bar.max]).toEqual([2, 5]);
    await vi.advanceTimersByTimeAsync(16_000);
    const button = cover()!.querySelector<HTMLButtonElement>("[data-semio-starting-cancel]")!;
    button.click(); button.click();
    expect(cancel).toHaveBeenCalledTimes(1);
    expect(button.disabled).toBe(true);
    expect(cover()!.textContent).toContain("cancelling");
    for (const recovery of cover()!.querySelectorAll<HTMLButtonElement>("button:not([data-semio-starting-cancel])")) recovery.click();
    expect(chosen).toEqual([]);
    end();
  });
  it("does not race an in-flight recovery action with cancellation", async () => {
    const cancel = vi.fn();
    let finish!: () => void;
    const end = startingCoverV1({ host: document, words: word => word, named: true, cancel, previous: () => new Promise<void>(resolve => { finish = resolve; }), save: async () => {}, fresh: async () => {} });
    await vi.advanceTimersByTimeAsync(20_000);
    const actions = cover()!.querySelectorAll<HTMLButtonElement>("button");
    actions[1]!.click();
    expect([...actions].every(button => button.disabled)).toBe(true);
    actions[0]!.click();
    expect(cancel).not.toHaveBeenCalled();
    finish();
    await vi.advanceTimersByTimeAsync(0);
    expect([...actions].every(button => !button.disabled)).toBe(true);
    end();
  });
  it("keeps the ways for a drawing that never opens", async () => {
    start();
    await vi.advanceTimersByTimeAsync(3_600_000);
    expect(ways()).toHaveLength(4);
  });
});
