import { describe, expect, it } from "vitest";
import Ajv from "ajv";
import { ShardCoreModules } from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./🧫️fixtures/🔣️.json" with { type: "json" };
import { evaluateGeneratedSourceV1 } from "../../../../🏃️process/📦️packages/🟦️typescript/🧪️testing/🧩️extracted-function/🟦️.ts";

/** 🧪️ Laws of {@link ShardCoreModules}, driven by the language-agnostic fixture: one compilation per served URL for any number of activations, a seed adopted without compiling, and every entry dropped with its last holder. V8's own `WebAssembly` compiles the fixture module, and its instances prove that one compiled module serves independent memories. */
const bytes = Uint8Array.from(fixture.module.hex.match(/../gu)!.map((pair) => Number.parseInt(pair, 16)));

describe("ShardCoreModules", () => {
  it("validates its fixture with an independent JSON schema validator", () => {
    const ajv = new Ajv({ strict: true, allErrors: true });
    const valid = ajv.validate(schema, fixture);
    expect(ajv.errors ?? []).toEqual([]);
    expect(valid).toBe(true);
  });

  for (const testCase of fixture.cases) {
    it(testCase.id, async () => {
      const seed = await WebAssembly.compile(bytes);
      const modules = new ShardCoreModules((_url) => WebAssembly.compile(bytes));
      for (const step of testCase.steps as readonly ({ acquire: string; holder: string; seeded?: boolean } | { release: string; dropped: string[] })[]) {
        if ("acquire" in step) expect(await modules.acquire(step.holder, step.acquire, step.seeded ? seed : undefined)).toBeInstanceOf(WebAssembly.Module);
        else expect(modules.release(step.release).sort()).toEqual([...step.dropped].sort());
      }
      expect(modules.compilations).toBe(testCase.expected.compilations);
      expect(Object.fromEntries([...modules.entries.values()].map(({ url }) => [url, modules.holders(url)]))).toEqual(testCase.expected.held);
      expect(modules.seeds()).toHaveLength(testCase.expected.seeds);
    });
  }

  it("compiles once for N instances whose memories stay independent, and closing them releases the entry", async () => {
    const modules = new ShardCoreModules((_url) => WebAssembly.compile(bytes));
    const holders = [...new Set(fixture.module.calls.map((call) => call.holder))];
    const instances = new Map<string, WebAssembly.Instance>();
    for (const holder of holders) instances.set(holder, new WebAssembly.Instance(await modules.acquire(holder, "core.wasm")));
    const advance = (holder: string, delta: number) => (instances.get(holder)!.exports[fixture.module.export] as (delta: number) => number)(delta);
    expect(fixture.module.calls.map((call) => advance(call.holder, call.delta))).toEqual(fixture.module.results);
    expect(modules.compilations).toBe(1);
    expect(new Set([...instances.values()].map((instance) => instance.exports.memory)).size).toBe(holders.length);
    expect(holders.flatMap((holder) => modules.release(holder))).toEqual(["core.wasm"]);
    expect(modules.entries.size).toBe(0);
    expect(modules.seeds()).toEqual([]);
  });

  it("leaves no entry behind for a failed compilation and compiles again for the next holder", async () => {
    let attempts = 0;
    const modules = new ShardCoreModules((_url) => (attempts += 1) === 1 ? Promise.reject(new Error("core-module.fetch-failed")) : WebAssembly.compile(bytes));
    await expect(modules.acquire("a#1", "core.wasm")).rejects.toThrow("core-module.fetch-failed");
    expect(modules.entries.size).toBe(0);
    expect(await modules.acquire("b#2", "core.wasm")).toBeInstanceOf(WebAssembly.Module);
    expect(modules.compilations).toBe(2);
  });

  it("shares compiled cores and exports seeds only for the exact activation grant", async () => {
    const url = "core.wasm";
    const [small, large] = fixture.memoryGrants;
    const compileOrder: (number | null)[] = [];
    const modules = new ShardCoreModules(async (_url: string, grant: number | null) => {
      compileOrder.push(grant);
      return WebAssembly.compile(bytes);
    });
    const [smallModule, largeModule, reused, uncapped] = await Promise.all([
      modules.acquire("small", url, undefined, small),
      modules.acquire("large", url, undefined, large),
      modules.acquire("same", url, undefined, small),
      modules.acquire("uncapped", url),
    ]);
    expect(compileOrder).toEqual([small, large, null]);
    expect(reused).toBe(smallModule);
    expect(new Set([smallModule, largeModule, uncapped]).size).toBe(3);
    expect(modules.seeds(small)).toEqual([[url, smallModule]]);
    expect(modules.seeds(large)).toEqual([[url, largeModule]]);
    expect(modules.seeds()).toEqual([[url, uncapped]]);
    expect(modules.release("small")).toEqual([]);
    expect(modules.release("same")).toEqual([url]);
    expect(modules.seeds(small)).toEqual([]);
    expect(modules.seeds(large)).toEqual([[url, largeModule]]);
  });

  it("does not give a malformed grant an already-compiled uncapped core", async () => {
    const url = "core.wasm";
    const modules = new ShardCoreModules((_url: string, grant: number | null) => grant === null
      ? WebAssembly.compile(bytes)
      : Promise.reject(new Error("guest-memory.maximum-invalid")));
    const uncapped = await modules.acquire("uncapped", url);
    await expect(modules.acquire("invalid", url, undefined, Number.NaN)).rejects.toThrow("guest-memory.maximum-invalid");
    expect(modules.seeds()).toEqual([[url, uncapped]]);
  });

  for (const testCase of fixture.cancellationCases) {
    it(testCase.id, async () => {
      let signal!: AbortSignal;
      const modules = new ShardCoreModules((_url: string, _grant: number | null, current: AbortSignal) => {
        signal = current;
        return new Promise<WebAssembly.Module>((_resolve, reject) => current.addEventListener("abort", () => reject(current.reason), { once: true }));
      });
      const pending = testCase.holders.map(holder => modules.acquire(holder, "core.wasm").catch(() => undefined));
      const observed = testCase.releases.map(holder => { modules.release(holder); return signal.aborted; });
      expect(observed).toEqual(testCase.aborted);
      await Promise.all(pending);
    });
  }

  it("keeps a replacement compilation when an abandoned generation settles late", async () => {
    const pending: ((module: WebAssembly.Module) => void)[] = [];
    const modules = new ShardCoreModules(() => new Promise<WebAssembly.Module>(resolve => pending.push(resolve)));
    const abandoned = modules.acquire("actor#1", "core.wasm");
    modules.release("actor#1");
    const current = modules.acquire("actor#2", "core.wasm");
    const seed = await WebAssembly.compile(bytes);
    pending[0]!(seed);
    await abandoned;
    expect(modules.holders("core.wasm")).toBe(1);
    expect(modules.seeds()).toEqual([]);
    pending[1]!(seed);
    await current;
    expect(modules.seeds()).toEqual([["core.wasm", seed]]);
  });

  it("keeps bootstrap and deferred compilation ownership separate", async () => {
    const pending = new Map<string, { signal: AbortSignal; resolve: (value: WebAssembly.Module) => void }>();
    const modules = new ShardCoreModules((_url: string, _grant: number | null, signal: AbortSignal, mode: string) => new Promise<WebAssembly.Module>(resolve => pending.set(mode, { signal, resolve })));
    const normal = modules.acquire("bootstrap#1", "core.wasm", undefined, null, "normal");
    const deferred = modules.acquire("optional#2", "core.wasm", undefined, null, "deferred");
    const sibling = modules.acquire("optional#3", "core.wasm", undefined, null, "deferred");
    expect([...pending.keys()].sort()).toEqual([...fixture.recoveryModes].sort());
    modules.release("optional#2");
    expect(pending.get("deferred")!.signal.aborted).toBe(false);
    modules.release("optional#3");
    expect(pending.get("deferred")!.signal.aborted).toBe(true);
    expect(pending.get("normal")!.signal.aborted).toBe(false);
    const seed = await WebAssembly.compile(bytes);
    pending.get("normal")!.resolve(seed); pending.get("deferred")!.resolve(seed);
    await Promise.all([normal, deferred, sibling]);
  });

  it("is self-contained, so the generated shard worker can embed its source text", async () => {
    const embedded = evaluateGeneratedSourceV1(ShardCoreModules.toString(), "ShardCoreModules") as typeof ShardCoreModules;
    const modules = new embedded((_url: string) => WebAssembly.compile(bytes));
    await Promise.all(["a#1", "b#2", "c#3"].map((holder) => modules.acquire(holder, "core.wasm")));
    expect(modules.compilations).toBe(1);
    expect(modules.release("a#1")).toEqual([]);
  });
});
