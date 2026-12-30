import { extensionPackageFixtureV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏪️store/📥️installation/🧪️tests/🧫️fixtures/🟦️.ts";
import { proveExtensionReceiptAdmission } from "./extension-store-receipt-proof.ts";
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import cases from "./extension-store-generations.cases.json";
import { createExtensionStore, EXTENSION_STATIC_ROUTE, EXTENSION_WATCH_MARKER, packExtensionPackage } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏪️store/📥️installation/🟦️.ts";

test("package replacement, rejection and withdrawal preserve previously issued bytes", async () => {
  const root = mkdtempSync(join(import.meta.dirname, "🗑️generated", "generations-"));
  const oracle = new Database(":memory:");
  try {
    oracle.exec("create table retained (id integer primary key); create table current (id integer)");
    const manifest = { extensionId: "fixture", directoryName: "🧩️fixture", label: { native: { en: "Fixture", de: "Beispiel" }, reuse: { en: "Fixture", de: "Beispiel" } }, version: "1.0.0", extends: "s", capabilities: [], dependencies: [{ pluginId: "s", version: "=1.0.0" }], topicContributions: [], contributions: [], packageFormat: 1 };
    const source = join(root, manifest.directoryName);
    mkdirSync(source);
    writeFileSync(join(source, "source-owned"), "source");
    const issued = new Map<number, string>();
    const packages = [1, 2].map(generation => packExtensionPackage(extensionPackageFixtureV1({ manifest, assets: new Map([["generation", Uint8Array.of(generation)]]) })));
    let materialized = 0;
    let reject = false;
    let cancel: AbortController | undefined;
    const store = createExtensionStore({ installRoot: root, repoRoot: root, materializer: async input => {
      materialized++;
      writeFileSync(join(input.outDir, "module.js"), input.assets.get("generation")!);
      if (reject) throw Error("generation candidate failed");
      cancel?.abort(new Error("generation cancelled"));
      return { moduleUrl: (input.moduleDirectoryUrl ?? EXTENSION_STATIC_ROUTE + "/" + input.directoryName) + "/module.js" };
    } });
    for (const step of cases) {
      if (step.operation === "install") {
        oracle.query("insert or ignore into retained values (?)").run(step.generation);
        oracle.exec("delete from current");
        oracle.query("insert into current values (?)").run(step.generation);
        const installed = await store.installFromBytes(packages[step.generation - 1]!);
        expect(installed.moduleUrl).toEndWith("/" + installed.packageHash + "/module.js");
        if (issued.has(step.generation)) expect(installed.moduleUrl).toBe(issued.get(step.generation)!);
        issued.set(step.generation, installed.moduleUrl);
      } else if (step.operation === "reject") {
        reject = true;
        await expect(store.installFromBytes(packages[step.generation - 1]!)).rejects.toThrow("generation candidate failed");
        reject = false;
      } else if (step.operation === "cancel") {
        cancel = new AbortController();
        await expect(store.installFromBytes(packages[step.generation - 1]!, cancel.signal)).rejects.toThrow("generation cancelled");
        cancel = undefined;
      } else {
        oracle.exec("delete from current");
        await store.uninstall(manifest.extensionId);
      }
      const current = oracle.query<{ id: number }, []>("select id from current").get()?.id ?? null;
      const retained = oracle.query<{ id: number }, []>("select id from retained order by id").all().map(row => row.id);
      expect([current, retained]).toEqual([step.current, step.issued]);
      expect((await store.listInstalled()).map(row => row.moduleUrl)).toEqual(current === null ? [] : [issued.get(current)]);
      for (const generation of retained) {
        const path = issued.get(generation)!.slice(EXTENSION_STATIC_ROUTE.length + 1);
        expect(readFileSync(join(root, path))[0]).toBe(generation);
      }
      expect(readFileSync(join(source, "source-owned"), "utf8")).toBe("source");
    }
    expect(materialized).toBe(4);
  } finally {
    oracle.close();
    rmSync(root, { recursive: true, force: true });
  }
});

test("the worker admission reads the canonical compiler receipt retained by the store", async () => {
  await proveExtensionReceiptAdmission(false);
});

test("failure to signal a roster change keeps the published generation intact", async () => {
  const root = mkdtempSync(join(import.meta.dirname, "🗑️generated", "wm-"));
  const marker = join(root, EXTENSION_WATCH_MARKER);
  const packed = packExtensionPackage(extensionPackageFixtureV1());
  const store = createExtensionStore({ installRoot: root, repoRoot: root, materializer: async input => {
    writeFileSync(join(input.outDir, "module.js"), "export {};");
    return { moduleUrl: input.moduleDirectoryUrl + "/module.js" };
  } });
  try {
    mkdirSync(marker);
    await expect(store.installFromBytes(packed)).rejects.toThrow();
    expect(await store.listInstalled()).toEqual([]);
    rmSync(marker, { recursive: true });
    const installed = await store.installFromBytes(packed);
    rmSync(marker);
    mkdirSync(marker);
    await expect(store.uninstall(installed.extensionId)).rejects.toThrow();
    expect(await store.listInstalled()).toEqual([installed]);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("withdrawn snapshot requests do not read a later publication", async () => {
  const root = mkdtempSync(join(import.meta.dirname, "🗑️generated", "sr-"));
  const entered = Promise.withResolvers<void>();
  const release = Promise.withResolvers<void>();
  const materializer = async (input: Parameters<Parameters<typeof createExtensionStore>[0]["materializer"]>[0]) => {
    writeFileSync(join(input.outDir, "module.js"), "export {};");
    return { moduleUrl: input.moduleDirectoryUrl + "/module.js" };
  };
  const store = createExtensionStore({ installRoot: root, repoRoot: root, materializer });
  const writer = createExtensionStore({ installRoot: root, repoRoot: root, materializer, mutate: async work => {
    entered.resolve();
    await release.promise;
    return work();
  } });
  const abort = new AbortController();
  const reason = new Error("snapshot owner stopped");
  let observed = false;
  const publishing = writer.installFromBytes(packExtensionPackage(extensionPackageFixtureV1()));
  try {
    await entered.promise;
    const reading = store.withInstalledSnapshot(() => { observed = true; }, abort.signal);
    abort.abort(reason);
    await expect(reading).rejects.toBe(reason);
    expect(observed).toBe(false);
  } finally {
    release.resolve();
    await publishing;
    rmSync(root, { recursive: true, force: true });
  }
});

test("extension downloads refuse a body above the package limit before materialization", async () => {
  const root = mkdtempSync(join(import.meta.dirname, "🗑️generated", "bl-"));
  const originalFetch = globalThis.fetch;
  let read = false;
  let cancelled = false;
  const source = new ReadableStream<Uint8Array>({
    pull() { read = true; },
    cancel() { cancelled = true; },
  }, { highWaterMark: 0 });
  const response = new Response(source, { headers: { "content-length": String(Number.MAX_SAFE_INTEGER) } });
  Object.defineProperty(response, "arrayBuffer", { value: () => { throw new Error("Unbounded download"); } });
  globalThis.fetch = (() => Promise.resolve(response)) as typeof fetch;
  const store = createExtensionStore({ installRoot: root, repoRoot: root, materializer: async () => { throw Error("No package to materialize"); } });
  try {
    await expect(store.installFromUrl("http://localhost/extension.sxt")).rejects.toThrow(/package size limit/);
    expect([read, cancelled, (await store.listInstalled()).length]).toEqual([false, true, 0]);
  } finally {
    globalThis.fetch = originalFetch;
    await source.cancel();
    rmSync(root, { recursive: true, force: true });
  }
});
