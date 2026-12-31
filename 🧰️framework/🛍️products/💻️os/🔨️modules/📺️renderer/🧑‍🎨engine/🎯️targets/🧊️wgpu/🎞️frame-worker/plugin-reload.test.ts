import { expect, test } from "bun:test";
import { stagePluginReplacements } from "./plugin-reload.ts";
import { createDetachedPluginRetirements } from "../../../🧱️elements/🔌️PluginRuntime/🪢️handle-scope/detached-retirement.ts";
import { Database } from "bun:sqlite";
import retirementCases from "./plugin-detached-retirement.cases.json" with { type: "json" };
import progressCases from "./plugin-reload-progress.cases.json" with { type: "json" };
import suppressionCases from "./plugin-reload-suppression.cases.json" with { type: "json" };
import { ManualPluginSuppression } from "./manual-suppression.ts";

test("a detached owner holds its reserved retirement slot across a transient refusal", async () => {
  const stop = new AbortController();
  const errors: unknown[] = [];
  const retired = Promise.withResolvers<void>();
  const queue = createDetachedPluginRetirements(stop.signal, error => errors.push(error), 1);
  const claim = queue.reserve();
  const db = new Database(":memory:");
  let attempts = 0;
  try {
    db.exec("create table custody (slot integer primary key); insert into custody values (1)");
    const oracle = db.query("insert into custody values (1) on conflict do nothing returning slot");
    const available = () => {
      try { queue.reserve().release(); return true; }
      catch (error) {
        expect((error as Error).message).toBe("plugin-retirement.capacity");
        return false;
      }
    };
    claim.retire(async () => {
      attempts++;
      if (attempts === 1) throw Error("transient actor disposal refusal");
      retired.resolve();
    });
    await Promise.resolve();
    const failed = { attempts, available: available(), reported: errors.length };
    expect(failed.available).toBe(oracle.get() !== null);
    expect(failed).toEqual(retirementCases.afterRefusal);
    await retired.promise;
    await Promise.resolve();
    db.exec("delete from custody");
    const completed = { attempts, available: available(), reported: errors.length };
    expect(completed.available).toBe(oracle.get() !== null);
    expect(completed).toEqual(retirementCases.afterRetry);
  } finally {
    stop.abort();
    db.close();
  }
});

test("a cancelled preparation keeps retirement custody until the late candidate closes", async () => {
  const worker = new AbortController();
  const operation = new AbortController();
  const queue = createDetachedPluginRetirements(worker.signal, () => {}, 1);
  const { ports } = fixture();
  const original = await ports.prepare("a");
  const candidate = Promise.withResolvers<typeof original>();
  const disposed = Promise.withResolvers<void>();
  try {
    const staging = stagePluginReplacements(["a"], {
      ...ports,
      reserveRetirement: queue.reserve,
      prepare: () => candidate.promise,
    }, operation.signal);
    operation.abort(Error("withdrawn"));
    await expect(staging).rejects.toThrow("withdrawn");
    expect(queue.reserve).toThrow("plugin-retirement.capacity");
    candidate.resolve({ ...original, dispose: async () => { disposed.resolve(); } });
    await disposed.promise;
    await Promise.resolve();
    queue.reserve().release();
  } finally {
    worker.abort();
  }
});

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
        check: () => {},
        publish: () => `new-${id}`,
        dispose: async () => { discarded.push(id); },
      };
    },
    publishBatch(ordered: readonly { replacement: { generationId: string; bridge: unknown; dispose(): Promise<void> } }[]) {
      return ordered.map(({ replacement }) => {
        if (!("check" in replacement) || typeof replacement.check !== "function" || !("publish" in replacement) || typeof replacement.publish !== "function") throw Error("invalid fixture candidate");
        replacement.check();
        return replacement.publish() as string;
      });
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

test("group staging keeps unselected prerequisite suppression until explicit commit", async () => {
  for (const scenario of suppressionCases) {
    const policy = new ManualPluginSuppression(), selected = new Set(scenario.selected);
    const state = fixture();
    for (const id of scenario.suppressed) policy.retired(id);
    const ports = { ...state.ports,
      admit: (id: string) => policy.requireSelected(id, selected),
      prepare: async (id: string) => ({ ...await state.ports.prepare(id), dependencies: id === "a" ? ["b"] : [] }),
      replace: (id: string, value: string) => { policy.committed(id, selected.has(id)); return state.ports.replace(id, value); },
    };
    if (scenario.outcome === "refused") await expect(stagePluginReplacements(scenario.selected, ports, new AbortController().signal)).rejects.toThrow("suppressed-prerequisite");
    else {
      const lease = await stagePluginReplacements(scenario.selected, ports, new AbortController().signal);
      if (scenario.outcome === "cancelled") lease.cancel(); else lease.commit();
    }
    expect(scenario.suppressed.filter(id => policy.contains(id))).toEqual(scenario.remaining);
  }
});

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
  expect(reload).toContain("active.abort.abort()");
  expect(reload).toContain("active.cancel?.()");
  expect(reload).not.toContain("lazyPluginInstalls.cancel");
});

for (const row of progressCases) {
  test(row.name, async () => {
    const state = fixture();
    const progress: Array<readonly [number, number]> = [];
    const prepared: string[] = [];
    const dependencies = new Map(Object.entries(row.dependencies));
    const lease = await stagePluginReplacements(row.selected, {
      ...state.ports,
      async prepare(id) {
        prepared.push(id);
        return {...await state.ports.prepare(id), dependencies: dependencies.get(id) ?? []};
      },
      progress: (complete, total) => progress.push([complete, total]),
    }, new AbortController().signal, new Set(row.resident ?? []));
    expect(prepared).toEqual(row.prepared);
    expect(progress).toEqual(row.progress.map(([complete, total]) => [complete!, total!] as const));
    lease.cancel();
  });
}

test("each candidate has its own cancellable deadline", async () => {
  const state = fixture();
  const operation = new AbortController();
  const deadlines = [new AbortController(), new AbortController()];
  const used: AbortSignal[] = [];
  let startedSecond!: () => void;
  let finishSecond!: (candidate: Awaited<ReturnType<typeof state.ports.prepare>>) => void;
  const secondStarted = new Promise<void>(resolve => { startedSecond = resolve; });
  const heldSecond = new Promise<Awaited<ReturnType<typeof state.ports.prepare>>>(resolve => { finishSecond = resolve; });
  const preparing = stagePluginReplacements(["a", "b"], {
    ...state.ports,
    deadline() { return deadlines[used.length]!.signal; },
    async prepare(id, signal) {
      used.push(signal);
      if (id === "a") return state.ports.prepare(id);
      startedSecond();
      return heldSecond;
    },
  }, operation.signal);
  await secondStarted;
  expect(used[1]).not.toBe(used[0]);
  deadlines[0]!.abort(new Error("first expired after preparation"));
  expect(used[1]!.aborted).toBe(false);
  deadlines[1]!.abort(new Error("second deadline"));
  await expect(preparing).rejects.toThrow("second deadline");
  expect(operation.signal.aborted).toBe(false);
  finishSecond(await state.ports.prepare("b"));
  await Promise.resolve();
  await Promise.resolve();
  expect(state.discarded).toEqual(["a", "b"]);
  expect([...state.current.values()]).toEqual(["old-a", "old-b"]);
  expect(state.released()).toBe(1);
});

test("an expired staged candidate leaves the entire group unpublished", async () => {
  const state = fixture();
  const deadlines = [new AbortController(), new AbortController()];
  let pending = 0;
  const lease = await stagePluginReplacements(["a", "b"], {
    ...state.ports,
    deadline() { return deadlines[pending++]!.signal; },
    async prepare(id, signal) {
      const prepared = await state.ports.prepare(id);
      return { ...prepared, check: () => signal.throwIfAborted() };
    },
  }, new AbortController().signal);
  deadlines[1]!.abort(new Error("second staged owner expired"));
  expect(() => lease.commit()).toThrow("second staged owner expired");
  expect([...state.current.values()]).toEqual(["old-a", "old-b"]);
});


test("Store generations coexist with one Hub generation in a group", async () => {
  const state = fixture();
  const ports = { ...state.ports, prepare: async (id: string) => ({ ...await state.ports.prepare(id), generationId: id === "a" ? "store-hash" : "hub-generation", generationSource: id === "a" ? "store" as const : "hub" as const }) };
  const lease = await stagePluginReplacements(["a", "b"], ports, new AbortController().signal);
  expect(lease.sources).toEqual(["store", "hub"]);
  lease.commit();
  expect([...state.current.values()]).toEqual(["new-a", "new-b"]);
});

test("Store candidates cannot hide a changing Hub generation", async () => {
  const state = fixture();
  const ports = { ...state.ports, prepare: async (id: string) => ({ ...await state.ports.prepare(id), generationId: id, generationSource: id === "b" ? "store" as const : "hub" as const }) };
  await expect(stagePluginReplacements(["a", "b", "c"], ports, new AbortController().signal)).rejects.toThrow("plugin-reload.hub-generation-changed");
});


test("portable generation custody cases", async () => {
  const cases = await Bun.file(new URL("./plugin-reload-generations.cases.json", import.meta.url)).json() as { name: string; candidates: { id: string; source: "hub" | "store" | "local"; generation: string }[]; accept: boolean }[];
  for (const scenario of cases) {
    const state = fixture();
    const ports = { ...state.ports, prepare: async (id: string) => {
      const candidate = scenario.candidates.find(row => row.id === id)!;
      return { ...await state.ports.prepare(id), generationId: candidate.generation, generationSource: candidate.source };
    } };
    const operation = stagePluginReplacements(scenario.candidates.map(row => row.id), ports, new AbortController().signal);
    if (scenario.accept) (await operation).cancel();
    else await expect(operation).rejects.toThrow("plugin-reload.hub-generation-changed");
  }
});

test("mixed Store publication retires only admitted exact owners", async () => {
  const state = fixture();
  const ports = { ...state.ports,
    publishBatch(ordered: readonly { replacement: { generationId: string; bridge: unknown; dispose(): Promise<void> } }[], removals: readonly string[]) {
      expect(removals).toEqual(["b"]);
      return state.ports.publishBatch(ordered);
    },
    remove(id: string) { const owner = state.current.get(id); state.current.delete(id); return owner; },
  };
  const lease = await stagePluginReplacements(["a"], ports, new AbortController().signal, new Set(), { removals: ["b"] });
  expect([...state.current.values()]).toEqual(["old-a", "old-b"]);
  lease.commit(["a"], ["b"]);
  expect([...state.current.values()]).toEqual(["new-a"]);
  expect(state.retired).toEqual(["old-a", "old-b"]);
});

test("removal-only Store publication is staged and cancelled safely", async () => {
  const state = fixture();
  const ports = { ...state.ports, publishBatch: (_: readonly never[], removals: readonly string[]) => { expect(removals).toEqual(["b"]); return []; }, remove(id: string) { const owner=state.current.get(id); state.current.delete(id); return owner; } };
  const first = await stagePluginReplacements([], ports, new AbortController().signal, new Set(), { removals: ["b"] });
  first.cancel();
  expect(state.current.has("b")).toBe(true);
  const second = await stagePluginReplacements([], ports, new AbortController().signal, new Set(), { removals: ["b"] });
  second.commit([], ["b"]);
  expect(state.current.has("b")).toBe(false);
  expect(state.retired).toEqual(["old-b"]);
});

test("partial Store delta discards blocked candidates and retains their predecessors", async () => {
  const state = fixture();
  const db = new Database(":memory:");
  db.exec("create table owners (id text primary key, generation text); insert into owners values ('a','old-a'), ('b','old-b')");
  const ports = { ...state.ports,
    publishBatch(ordered: readonly {id:string;replacement:{generationId:string;bridge:unknown;dispose():Promise<void>}}[], removed: readonly string[]) {
      db.transaction(() => { for (const id of removed) db.query("delete from owners where id = ?").run(id); for (const row of ordered) db.query("update owners set generation = ? where id = ?").run("new-"+row.id,row.id); })();
      return state.ports.publishBatch(ordered);
    },
    remove(id:string) { const owner=state.current.get(id); state.current.delete(id); return owner; },
  };
  try {
    const lease = await stagePluginReplacements(["a","b"], ports, new AbortController().signal, new Set(), {removals:[], allowPartial:true});
    lease.commit(["a"], []);
    expect([...state.current]).toEqual((db.query("select id, generation from owners order by id").all() as {id:string;generation:string}[]).map(row => [row.id,row.generation]));
    expect(state.discarded).toEqual(["b"]);
    expect(state.retired).toEqual(["old-a"]);
  } finally { db.close(); }
});

test("one failed Store candidate leaves its predecessor while independent work publishes", async () => {
  const state = fixture("b");
  const lease = await stagePluginReplacements(["a", "b"], state.ports, new AbortController().signal, new Set(), { removals: [], allowPartial: true, allowFailures: true });
  expect(lease.failures).toEqual([{id:"b", error:"proof failed"}]);
  expect(lease.ids).toEqual(["a"]);
  lease.commit(["a"], []);
  expect([...state.current]).toEqual([["a","new-a"],["b","old-b"]]);
});

test("synchronous Store preemption releases reservations and retains late candidate cleanup", async () => {
  const state=fixture();
  const abort=new AbortController();
  const pending=Promise.withResolvers<Awaited<ReturnType<typeof state.ports.prepare>>>();
  let cancel: (() => void) | undefined;
  const slow=stagePluginReplacements(["a"], { ...state.ports, bindCancellation: value => { cancel=value; }, prepare: () => pending.promise }, abort.signal);
  void slow.catch(() => {});
  abort.abort();
  cancel!();
  expect(state.released()).toBe(1);
  const manual=await stagePluginReplacements(["b"], state.ports, new AbortController().signal);
  manual.commit();
  pending.resolve(await state.ports.prepare("a"));
  await expect(slow).rejects.toThrow();
  await Promise.resolve();
  expect(state.discarded).toEqual(["a"]);
  expect([...state.current]).toEqual([["a","old-a"],["b","new-b"]]);
  expect(state.released()).toBe(2);
});

test("partial group refuses a missing prerequisite and publishes the independent branch atomically", async () => {
  const state=fixture();
  const lease=await stagePluginReplacements(["a","b"], { ...state.ports, prepare: async id => { if(id==="missing") throw Error("plugin-reload.local-unavailable: missing"); return {...await state.ports.prepare(id),dependencies:id==="a"?["missing"]:[]}; } }, new AbortController().signal, new Set(), {removals:[],allowPartial:true,allowFailures:true,allowFailure:(_id,error)=>error instanceof Error && error.message.startsWith("plugin-reload.local-unavailable:")});
  expect(lease.failures).toEqual([{id:"missing",error:"plugin-reload.local-unavailable: missing"}]);
  expect(() => lease.commit(["a"])).toThrow("plugin-reload.incomplete-subset: missing");
  lease.commit(["b"]);
  expect([...state.current]).toEqual([["a","old-a"],["b","new-b"]]);
  expect(state.discarded).toEqual(["a"]);
});
