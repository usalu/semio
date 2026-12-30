import { mock, test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { ActivationRegistry, type PluginPackageDescriptor } from "@semio-tech/framework";
import cases from "./wgpu-worker-atomic-publication.cases.json";
const runtimeUrl = new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🧵️shard-and-actor-calls/🟦️.ts", import.meta.url);
const runtime = await import(runtimeUrl.href);
let registry: ActivationRegistry;
const noActors = Object.freeze({});
mock.module(runtimeUrl.href, () => ({ ...runtime, getActivationRegistry: () => registry, getShardClient: () => noActors }));
const loaderUrl = new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/🟦️.ts", import.meta.url);
const { preparePluginModule, publishWgpuPluginBatchV1 } = await import(loaderUrl.href) as typeof import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/🟦️.ts");
const { loadedWgpuHandles, contributionManifests } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🎛️contributions-and-effects/🟦️.ts");

test("actual WGPU loader publishes exact owners together or keeps all predecessors", async () => {
  const oracle = new Database(":memory:");
  const verdict = oracle.query<{ accept: number }, [number, number, number]>("select not (?1 or ?2 or ?3) accept");
  try {
    expect(cases.length).toBe(5);
    for (const row of cases) {
      registry = new ActivationRegistry({ shardClient: noActors as never, defaultBudget: { fuel: 1, wallMs: 1, memoryBytes: 1, uiNodes: 1, mailboxLen: 1, maxEffects: 1, maxPatchBytes: 1, maxFrames: 1 }, maxResidentActors: 1 });
      const modules = [];
      const prepare = async (id: string, version: string, signal?: AbortSignal) => {
        const manifest = { pluginId: id, version, apps: [], dependencies: [] } as unknown as PluginPackageDescriptor["manifest"];
        const prepared = await preparePluginModule(id, "/" + id + "/" + version, signal, { manifest, packageId: "semio:" + id, componentSha256: "a".repeat(64) }, () => []);
        modules.push(prepared);
        return prepared;
      };
      try {
        const old = await prepare("a", "1.0.0");
        old.publish();
        const first = await prepare("a", "2.0.0");
        const expires = new AbortController();
        const second = await prepare("b", "2.0.0", expires.signal);
        const foreign = row.foreign ? await prepare("b", "3.0.0") : undefined;
        foreign?.publish();
        const displaced = row.displaced ? await prepare("a", "3.0.0") : undefined;
        if (displaced) { await old.dispose(); displaced.publish(); }
        if ("ordinary" in row && row.ordinary) {
          expect(() => first.publish()).toThrow();
          expect(registry.manifestFor("a")?.moduleUrl).toBe("/a/1.0.0");
        }
        if (row.expired) expires.abort(new Error("candidate expired"));
        const allowed = Boolean(verdict.get(Number(row.foreign), Number(row.expired), Number(row.displaced))?.accept);
        expect(allowed).toBe(row.accept);
        const publish = () => publishWgpuPluginBatchV1([{ candidate: first, predecessor: old.handle }, { candidate: second, predecessor: undefined }]);
        if (allowed) {
          expect(publish()).toEqual([first.handle, second.handle]);
          await old.dispose();
        } else expect(publish).toThrow();
        expect(registry.manifestFor("a")?.moduleUrl).toBe(allowed ? "/a/2.0.0" : row.displaced ? "/a/3.0.0" : "/a/1.0.0");
        expect(registry.manifestFor("b")?.moduleUrl).toBe(allowed ? "/b/2.0.0" : row.foreign ? "/b/3.0.0" : undefined);
        expect(loadedWgpuHandles.get("a")).toBe(allowed ? first.handle : displaced?.handle ?? old.handle);
        expect(loadedWgpuHandles.get("b")).toBe(allowed ? second.handle : foreign?.handle);
        expect(contributionManifests.get("a")?.version).toBe(allowed ? "2.0.0" : row.displaced ? "3.0.0" : "1.0.0");
      } finally {
        await Promise.all(modules.map(module => module.dispose()));
      }
      expect(loadedWgpuHandles.size).toBe(0);
    }
  } finally { oracle.close(); }
});
