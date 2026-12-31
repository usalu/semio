/** 🪟️ Window config packs kept per document: captured after a change, loaded back through the engine's own entry point, bounded, and never taken from a document that is still opening. */
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { KEPT_VIEW_DOCUMENTS } from "../../🟦️.ts";
import { createKeptWindowConfigsV1, keptWindowConfigCaptureV1, type KeptConfigProgramV1 } from "../🟦️.ts";
import fixture from "./🔣️.json";
import mixedAction from "./mixed-action.json";
import cancelledRestore from "./cancel-restore.json";

type Step = { stored?: string[]; tab: number; shows?: string | null; configs?: Record<string, string>; change?: boolean; named?: boolean; opening?: boolean; open?: string; refuses?: string; loads?: Record<string, string>; forget?: string };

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
  const settle = () => vi.runAllTimersAsync();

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
        if (step.stored) expect((shelf.values.get(`document/${step.open}`) as readonly { window_id: string }[]).map((entry) => entry.window_id)).toEqual(step.stored);
        if (step.refuses) expect((shelf.values.get(`document/${step.open}`) as readonly { window_id: string }[]).map((entry) => entry.window_id)).toContain(step.refuses);
      }
    }
  });

  it("retains the window side of a settled document mutation for the same document", async () => {
    const shelf = shelfOf();
    const tab = tabOf(shelf);
    const fresh = tabOf(shelf);
    const read = vi.spyOn(tab.program, "readWindowConfigPacks");
    const put = vi.spyOn(shelf, "put");
    tab.state.shows = mixedAction.document;
    for (const step of mixedAction.steps) {
      tab.state.configs = { shape: step.shape, building: step.building };
      const mode = keptWindowConfigCaptureV1(step.kind, step.writes, step.outcome);
      if (mode !== null) tab.configs.touch(tab.program, 1, () => tab.state.shows, mode);
      await settle();
      expect(read).toHaveBeenCalledTimes(step.captures);
      expect(put.mock.calls.filter(([key]) => key === `document/${mixedAction.document}`)).toHaveLength(step.writesToShelf);
    }
    await fresh.configs.restore(fresh.program, 2, mixedAction.document);
    expect(fresh.state.loaded).toEqual(mixedAction.restored);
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
    await tab.configs.restore(tab.program, 2, "d0");
    expect(tab.state.loaded).toEqual({});
    await tab.configs.restore(tab.program, 2, `d${KEPT_VIEW_DOCUMENTS}`);
    expect(tab.state.loaded).toEqual({ map: "a" });
    tab.configs.touch(tab.program, 1, () => tab.state.shows);
    tab.state.shows = "elsewhere";
    await settle();
    expect(shelf.values.has("document/elsewhere")).toBe(false);
  });

  it("captures immediately and coalesces changes while a read is pending", async () => {
    const shelf = shelfOf();
    let release!: () => void;
    const gate = new Promise<void>((resolve) => { release = resolve; });
    const scenario = fixture.rapidChanges;
    const readings: string[] = [];
    let value = scenario.changes[0]!;
    const program: KeptConfigProgramV1 = {
      readWindowConfigPacks: async () => {
        const captured = value;
        readings.push(captured);
        if (readings.length === 1) await gate;
        return [{ window_id: "map", window_kind_id: "map", envelope_pack: [...new TextEncoder().encode(captured)] }];
      },
      loadWindowConfigPack: async () => {},
    };
    const configs = createKeptWindowConfigsV1(shelf, { get: () => null });
    configs.touch(program, 1, () => "doc");
    await Promise.resolve();
    expect(readings).toEqual([scenario.changes[0]]);
    for (const change of scenario.changes.slice(1)) {
      value = change;
      configs.touch(program, 1, () => "doc");
    }
    release();
    await settle();
    expect(readings).toEqual(scenario.captures);
    const entries = shelf.values.get("document/doc") as readonly { envelope_pack: Uint8Array }[];
    expect(new TextDecoder().decode(entries[0].envelope_pack)).toBe(scenario.saved);
  });

  it("gives a queued restore its turn before the next capture", async () => {
    const shelf = shelfOf();
    await shelf.put("document/other", [{ window_id: "map", window_kind_id: "map", envelope_pack: new Uint8Array() }]);
    const operations: string[] = [];
    let release!: () => void;
    const gate = new Promise<void>((resolve) => { release = resolve; });
    const program: KeptConfigProgramV1 = {
      readWindowConfigPacks: async () => {
        operations.push("capture");
        if (operations.length === 1) await gate;
        return [];
      },
      loadWindowConfigPack: async () => { operations.push("restore"); },
    };
    const configs = createKeptWindowConfigsV1(shelf, { get: () => null });
    configs.touch(program, 1, () => "doc");
    await Promise.resolve();
    configs.touch(program, 1, () => "doc");
    const restored = configs.restore(program, 2, "other");
    release();
    await restored;
    await settle();
    expect(operations).toEqual(["capture", "restore", "capture"]);
  });

  it.each(cancelledRestore.cases)("does not restore a cancelled instance while $phase", async ({ phase, before }) => {
    const base = shelfOf();
    const entries = ["first", "second"].map(window_id => ({ window_id, window_kind_id: window_id, envelope_pack: new Uint8Array([1]) }));
    await base.put("document/target", entries);
    await base.put("document/blocker", entries);
    const entered = Promise.withResolvers<void>(), release = Promise.withResolvers<void>();
    let blocked = false;
    const shelf = { ...base, get: async (key: string) => {
      if (!blocked && ((phase === "queued" && key === "document/blocker") || (phase === "reading" && key === "document/target"))) {
        blocked = true; entered.resolve(); await release.promise;
      }
      return base.get(key);
    } };
    const loaded: string[] = [];
    const program: KeptConfigProgramV1 = {
      readWindowConfigPacks: async () => [],
      loadWindowConfigPack: async (instance, entry) => {
        if (instance === 7) loaded.push(entry.window_id);
        if (!blocked && phase === "loading") { blocked = true; entered.resolve(); await release.promise; }
      },
    };
    const configs = createKeptWindowConfigsV1(shelf, { get: () => null });
    const blocker = phase === "queued" ? configs.restore(program, 3, "blocker") : undefined;
    if (blocker) await entered.promise;
    const controller = new AbortController();
    const cancelled = configs.restore(program, 7, "target", controller.signal);
    if (!blocker) await entered.promise;
    expect(loaded).toEqual(before);
    controller.abort();
    release.resolve();
    await blocker;
    await cancelled;
    expect(loaded).toEqual(before);
    loaded.length = 0;
    await configs.restore(program, 7, "target", new AbortController().signal);
    expect(loaded).toEqual(cancelledRestore.fresh);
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
