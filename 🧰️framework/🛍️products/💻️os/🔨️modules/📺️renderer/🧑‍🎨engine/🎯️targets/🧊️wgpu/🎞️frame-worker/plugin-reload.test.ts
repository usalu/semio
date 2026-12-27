import { expect, test } from "bun:test";
import { stagePluginReplacements } from "./plugin-reload.ts";

function fixture(failingId?: string) {
  const current = new Map([["a", "old-a"], ["b", "old-b"]]);
  const retired: string[] = [];
  const discarded: string[] = [];
  let released = 0;
  const ports = {
    async prepare(id: string) {
      if (id === failingId) throw new Error("proof failed");
      return {
        generationId: "generation-1",
        bridge: `bridge-${id}`,
        publish: () => `new-${id}`,
        dispose: async () => { discarded.push(id); },
      };
    },
    replace(id: string, handle: string) {
      const previous = current.get(id);
      current.set(id, handle);
      return previous;
    },
    async dispose(handle: string) { retired.push(handle); },
    release() { released++; },
    report(error: unknown) { throw error; },
  };
  return { current, retired, discarded, ports, released: () => released };
}

test("one failed component proof discards candidates and leaves every running generation", async () => {
  const state = fixture("b");
  await expect(stagePluginReplacements(["a", "b"], state.ports, new AbortController().signal)).rejects.toThrow("proof failed");
  expect([...state.current.values()]).toEqual(["old-a", "old-b"]);
  expect(state.discarded).toEqual(["a"]);
  expect(state.retired).toEqual([]);
  expect(state.released()).toBe(1);
});

test("shell admission sees every staged bridge before the group commits", async () => {
  const state = fixture();
  const lease = await stagePluginReplacements(["a", "b"], state.ports, new AbortController().signal);
  expect(lease.bridges).toEqual(["bridge-a", "bridge-b"]);
  expect([...state.current.values()]).toEqual(["old-a", "old-b"]);
  lease.commit();
  lease.cancel();
  expect(() => lease.commit()).toThrow();
  expect([...state.current.values()]).toEqual(["new-a", "new-b"]);
  expect(state.retired).toEqual(["old-a", "old-b"]);
  expect(state.discarded).toEqual([]);
  expect(state.released()).toBe(1);
});

test("a cancelled shell admission cannot commit a ready group", async () => {
  const state = fixture();
  const cancellation = new AbortController();
  const lease = await stagePluginReplacements(["a", "b"], state.ports, cancellation.signal);
  cancellation.abort();
  expect(() => lease.commit()).toThrow();
  lease.cancel();
  expect([...state.current.values()]).toEqual(["old-a", "old-b"]);
  expect(state.discarded).toEqual(["a", "b"]);
  expect(state.released()).toBe(1);
});

test("a changing Hub generation discards the entire staged group", async () => {
  const state = fixture();
  const ports = {
    ...state.ports,
    prepare: async (id: string) => ({ ...await state.ports.prepare(id), generationId: id }),
  };
  await expect(stagePluginReplacements(["a", "b"], ports, new AbortController().signal)).rejects.toThrow("plugin-reload.hub-generation-changed");
  expect([...state.current.values()]).toEqual(["old-a", "old-b"]);
  expect(state.discarded).toEqual(["a", "b"]);
  expect(state.released()).toBe(1);
});

import cases from "./plugin-reload.cases.json" with { type: "json" };

test("candidate dependencies extend only the nonresident required closure", async () => {
  for (const scenario of cases) {
    const state = fixture();
    const seen: string[] = [];
    const ports = { ...state.ports, prepare: async (id: string) => {
      seen.push(id);
      return { ...await state.ports.prepare(id), dependencies: (scenario.dependencies as Record<string, string[]>)[id] ?? [] };
    } };
    const lease = await stagePluginReplacements(scenario.selected, ports, new AbortController().signal, new Set(scenario.resident));
    expect(seen).toEqual(scenario.expected);
    expect(lease.ids).toEqual(scenario.expected);
    lease.cancel();
  }
});

test("cancellation while discovering a dependency discards the staged group", async () => {
  const state = fixture();
  const controller = new AbortController();
  const ports = { ...state.ports, prepare: async (id: string) => {
    const replacement = await state.ports.prepare(id);
    if (id === "a") controller.abort();
    return { ...replacement, dependencies: ["b"] };
  } };
  await expect(stagePluginReplacements(["a"], ports, controller.signal)).rejects.toThrow();
  expect(state.discarded).toEqual(["a"]);
  expect([...state.current.values()]).toEqual(["old-a", "old-b"]);
});

test("publication follows the admitted dependency order and rejects extra owners", async () => {
  const state = fixture();
  const order: string[] = [];
  const ports = { ...state.ports, replace(id: string, handle: string) { order.push(id); return state.ports.replace(id, handle); } };
  const lease = await stagePluginReplacements(["a", "b"], ports, new AbortController().signal);
  expect(() => lease.commit(["a", "other"])).toThrow("plugin-reload.invalid-publication-order");
  expect([...state.current.values()]).toEqual(["old-a", "old-b"]);
  lease.commit(["b", "a"]);
  expect(order).toEqual(["b", "a"]);
});

test("cancellation withdraws a stalled preparation and disposes its late result", async () => {
  const state = fixture();
  const controller = new AbortController();
  let finish!: () => void;
  let started!: () => void;
  const entered = new Promise<void>(resolve => { started = resolve; });
  const waiting = new Promise<void>(resolve => { finish = resolve; });
  const ports = { ...state.ports, prepare: async (id: string) => {
    if (id === "b") { started(); await waiting; }
    return { ...await state.ports.prepare(id), dependencies: id === "a" ? ["b"] : [] };
  } };
  const staging = stagePluginReplacements(["a"], ports, controller.signal);
  await entered;
  controller.abort();
  await expect(staging).rejects.toThrow();
  expect(state.released()).toBe(1);
  finish();
  await new Promise(resolve => setTimeout(resolve, 0));
  expect(state.discarded).toEqual(["a", "b"]);
});

test("lazy install and reload cancel different operations even when their labels match", async () => {
  const worker = await Bun.file(new URL("./🟦️.ts", import.meta.url)).text();
  const install = worker.slice(worker.indexOf("semioWgpuCancelPluginInstall = pluginId =>"), worker.indexOf("semioWgpuCancelPluginReload = operation =>"));
  expect(install).toContain("lazyPluginInstalls.cancel(pluginId)");
  expect(install).toContain("suppressedInstalls.withdraw(pluginId)");
  expect(install).not.toContain("activeReload.abort.abort()");
  const reload = worker.slice(worker.indexOf("semioWgpuCancelPluginReload = operation =>"), worker.indexOf("semioWgpuActivateOnDemand ="));
  expect(reload).toContain("if (activeReload?.operation !== operation) return false;");
  expect(reload).toContain("activeReload.abort.abort()");
  expect(reload).not.toContain("lazyPluginInstalls.cancel");
});
