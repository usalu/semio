import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { startingCoverV1 } from "../../../🚪️starting-cover/🟦️.ts";

const cover = () => document.querySelector("[data-semio-starting-cover]");
const ways = () => [...(cover()?.querySelectorAll("button") ?? [])].map((button) => button.textContent);
const start = () => {
  const chosen: string[] = [], way = (name: string) => async () => { chosen.push(name); return name === "openPrevious" ? ("noPrevious" as const) : undefined; };
  const end = startingCoverV1({ host: document, words: (word) => word, named: true, previous: way("openPrevious"), save: way("saveStored"), fresh: way("startNew") });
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
    expect([cover()?.textContent, ways()]).toEqual(["openingNamed", []]);
    end();
    expect(cover()).toBe(null);
  });
  it("offers three ways out after twenty seconds, none of which needs a program", async () => {
    const { chosen } = start();
    await vi.advanceTimersByTimeAsync(25_000);
    expect(ways()).toEqual(["openPrevious", "saveStored", "startNew"]);
    for (const button of cover()!.querySelectorAll("button")) button.click();
    await vi.advanceTimersByTimeAsync(0);
    expect(chosen).toEqual(["openPrevious", "saveStored", "startNew"]);
    expect(cover()!.querySelector("p")!.textContent).toBe("noPrevious");
    expect([...cover()!.querySelectorAll("button")].at(-1)!.nextElementSibling!.textContent).toBe("keptInList");
  });
  it("keeps the ways for a drawing that never opens", async () => {
    start();
    await vi.advanceTimersByTimeAsync(3_600_000);
    expect(ways()).toHaveLength(3);
  });
});
