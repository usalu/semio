import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { startingCoverV1, watchStartingPreviewV1 } from "../../../🚪️starting-cover/🟦️.ts";

const cover = () => document.querySelector("[data-semio-starting-cover]");
const ways = () => [...(cover()?.querySelectorAll("button") ?? [])].map((button) => button.textContent);
const start = () => {
  const chosen: string[] = [], way = (name: string) => async () => { chosen.push(name); return name === "openPrevious" ? ("noPrevious" as const) : undefined; };
  const end = startingCoverV1({ host: document, locale: "en", words: (word) => word, named: true, recovery: { previous: way("openPrevious"), save: way("saveStored"), fresh: way("startNew") }, cancel: () => {} });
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
  it("keeps the first drawing cancellable without offering recovery ways", async () => {
    const cancel = vi.fn();
    const end = startingCoverV1({ host: document, locale: "en", words: word => word, named: false, cancel });
    try {
      await vi.advanceTimersByTimeAsync(4_000);
      expect(cover()?.textContent).toBe("openingDrawingcancelOpening");
      await vi.advanceTimersByTimeAsync(16_000);
      expect(cover()?.textContent).toBe("takesLongcancelOpening");
      expect(ways()).toEqual(["cancelOpening"]);
      cover()?.querySelector("button")?.click();
      expect(cancel).toHaveBeenCalledOnce();
    } finally { end(); }
  });
  it("reports progress and requests cancellation once while preserving stored recovery", async () => {
    const cancel = vi.fn(), chosen: string[] = [];
    const end = startingCoverV1({ host: document, locale: "en", words: (word) => word, named: false, recovery: { previous: async () => { chosen.push("previous"); }, save: async () => { chosen.push("save"); }, fresh: async () => { chosen.push("fresh"); } }, cancel });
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
  it("lets cancellation stop an in-flight recovery action", async () => {
    const cancel = vi.fn();
    let finish!: () => void;
    const end = startingCoverV1({ host: document, locale: "en", words: word => word, named: true, cancel, recovery: { previous: () => new Promise<void>(resolve => { finish = resolve; }), save: async () => {}, fresh: async () => {} } });
    await vi.advanceTimersByTimeAsync(20_000);
    const actions = cover()!.querySelectorAll<HTMLButtonElement>("button");
    actions[1]!.click();
    expect(actions[0]!.disabled).toBe(false);
    expect([...actions].slice(1).every(button => button.disabled)).toBe(true);
    actions[0]!.click();
    expect(cancel).toHaveBeenCalledOnce();
    expect([...actions].every(button => button.disabled)).toBe(true);
    finish();
    await vi.advanceTimersByTimeAsync(0);
    expect([...actions].every(button => button.disabled)).toBe(true);
    end();
  });
  it("keeps the ways for a drawing that never opens", async () => {
    start();
    await vi.advanceTimersByTimeAsync(3_600_000);
    expect(ways()).toHaveLength(4);
  });
});


it("shows only the supplied saved preview and releases it on replacement or retirement", async () => {
 const create=vi.fn(()=>"blob:preview"),revoke=vi.fn(); vi.stubGlobal("URL",{createObjectURL:create,revokeObjectURL:revoke});
 try {
  const {end}=start(); end.preview(new Uint8Array([137,80,78,71,13,10,26,10]));
  await vi.advanceTimersByTimeAsync(4000);
  const image=cover()!.querySelector("[data-semio-starting-preview]") as HTMLImageElement;
  expect(image.getAttribute("src")).toBe("blob:preview"); expect(image.getAttribute("alt")).toBe("");
  end.preview(null); expect(revoke).toHaveBeenCalledWith("blob:preview"); expect(cover()!.querySelector("img")).toBeNull();
  end(); end.preview(new Uint8Array([137,80,78,71,13,10,26,10])); expect(create).toHaveBeenCalledTimes(1);
 } finally { vi.unstubAllGlobals(); }
});


it("withdraws a superseded preview and ignores late readback or cancellation", async () => {
 type PreviewStore = Parameters<typeof watchStartingPreviewV1>[0];
 let notify!: Parameters<PreviewStore["subscribe"]>[0]; const pending:((value:Uint8Array|null)=>void)[]=[]; const set=vi.fn(), stop=vi.fn(), abort=new AbortController();
 const source: PreviewStore = {subscribe: (listener, options) => { expect(options).toEqual({ local: true }); notify=listener; return stop; },thumbnailForArchive:()=>new Promise<Uint8Array|null>(resolve=>pending.push(resolve))};
 const dispose=watchStartingPreviewV1(source,"a",new Uint8Array([1]),abort.signal,set);
 notify({id:"other",revision:1}); expect(pending).toHaveLength(1);
 notify({id:"a",revision:2}); expect(pending).toHaveLength(2); pending[0]!(new Uint8Array([1])); await Promise.resolve();
 expect(set).not.toHaveBeenCalledWith(new Uint8Array([1])); pending[1]!(new Uint8Array([2])); await Promise.resolve(); expect(set).toHaveBeenLastCalledWith(new Uint8Array([2]));
 notify({id:"a",revision:3}); abort.abort(); pending[2]!(new Uint8Array([3])); await Promise.resolve(); expect(set).toHaveBeenLastCalledWith(null); expect(stop).toHaveBeenCalledOnce(); dispose();
});
