/** 🪟️ Window config packs kept per document: captured after a change, loaded back through the engine's own entry point, bounded, and never taken from a document that is still opening. */
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { KEPT_VIEW_DOCUMENTS } from "../../🟦️.ts";
import { createKeptWindowConfigsV1, KEPT_CONFIG_SETTLE_MS, type KeptConfigProgramV1 } from "../🟦️.ts";
import fixture from "./🔣️.json";

type Step = { tab: number; shows?: string | null; configs?: Record<string, string>; change?: boolean; named?: boolean; opening?: boolean; open?: string; refuses?: string; loads?: Record<string, string>; forget?: string };

const shelfOf = () => {
  const values = new Map<string, unknown>();
  return { values, get: async (key: string) => structuredClone(values.get(key)), put: async (key: string, value: unknown) => void values.set(key, structuredClone(value)), delete: async (key: string) => void values.delete(key) };
};

const tabOf = (shelf: ReturnType<typeof shelfOf>) => {
  const state = { opening: false, shows: null as string | null, configs: {} as Record<string, string>, refuses: "", loaded: {} as Record<string, string> };
  const program: KeptConfigProgramV1 = {
    readWindowConfigPacks: async () => Object.entries(state.configs).map(([window_id, text]) => ({ window_id, window_kind_id: window_id, envelope_pack: [...new TextEncoder().encode(text)] })),
    loadWindowConfigPack: async (_, entry) => {
      if (entry.window_id === state.refuses) throw new Error("refused");
      state.loaded[entry.window_id] = new TextDecoder().decode(Uint8Array.from(entry.envelope_pack));
    },
  };
  return { state, program, configs: createKeptWindowConfigsV1(shelf, { get: () => (state.opening ? ({} as never) : null) }) };
};

describe("kept window configs", () => {
  beforeEach(() => void vi.useFakeTimers());
  afterEach(() => void vi.useRealTimers());
  const settle = () => vi.advanceTimersByTimeAsync(KEPT_CONFIG_SETTLE_MS);

  it.each(fixture.sessions)("$id", async ({ steps }) => {
    const shelf = shelfOf();
    const tabs = new Map<number, ReturnType<typeof tabOf>>();
    for (const step of steps as readonly Step[]) {
      const tab = tabs.get(step.tab) ?? tabs.set(step.tab, tabOf(shelf)).get(step.tab)!;
      tab.state.opening = step.opening === true;
      if (step.shows !== undefined) tab.state.shows = step.shows;
      if (step.configs) tab.state.configs = step.configs;
      if (step.change) tab.configs.touch(tab.program, 1, () => tab.state.shows);
      if (step.named) tab.configs.named(tab.program, 1, () => tab.state.shows);
      if (step.forget !== undefined) await tab.configs.forget(step.forget);
      await settle();
      if (step.open !== undefined) {
        tab.state.refuses = step.refuses ?? "";
        tab.state.loaded = {};
        await tab.configs.restore(tab.program, 1, step.open);
        expect(tab.state.loaded).toEqual(step.loads);
        if (step.refuses) expect((shelf.values.get(`document/${step.open}`) as readonly { window_id: string }[]).map((entry) => entry.window_id)).toEqual(Object.keys(step.loads!));
      }
    }
  });

  it("keeps the newest documents only and drops a capture whose document left", async () => {
    const shelf = shelfOf();
    const tab = tabOf(shelf);
    tab.state.configs = { map: "a" };
    for (let at = 0; at <= KEPT_VIEW_DOCUMENTS; at += 1) {
      tab.state.shows = `d${at}`;
      tab.configs.touch(tab.program, 1, () => tab.state.shows);
      await settle();
    }
    expect(shelf.values.has("document/d0")).toBe(false);
    expect(shelf.values.size).toBe(KEPT_VIEW_DOCUMENTS + 1);
    tab.configs.touch(tab.program, 1, () => tab.state.shows);
    tab.state.shows = "elsewhere";
    await settle();
    expect(shelf.values.has("document/elsewhere")).toBe(false);
  });

  it("stays silent when the storage refuses", async () => {
    const refused = async (): Promise<never> => { throw new Error("refused"); };
    const configs = createKeptWindowConfigsV1({ get: refused, put: refused, delete: refused }, { get: () => null });
    const tab = tabOf(shelfOf());
    configs.touch(tab.program, 1, () => "first");
    await settle();
    await expect(configs.restore(tab.program, 1, "first")).resolves.toBeUndefined();
    await expect(configs.forget("first")).resolves.toBeUndefined();
  });
});
