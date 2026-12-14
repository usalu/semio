import { expect, spyOn, test } from "bun:test";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { browserFactoryReceiptFileV1, pluginComponentBridgeSource } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts";
import fixture from "./factory-content-key.json" with { type: "json" };

test("grouped bridge caches the receipt digest for the selected factory only", async () => {
  const { components } = fixture;
  const artifacts = join(import.meta.dir, "🗑️generated");
  await mkdir(artifacts, { recursive: true });
  const dir = await mkdtemp(join(artifacts, "fac-"));
  const seen: string[] = [];
  const fetcher = spyOn(globalThis, "fetch").mockImplementation(async input => {
    const name = decodeURIComponent(new URL(String(input)).pathname.split("/").at(-1)!);
    seen.push(name);
    const component = components.find(row => row.receipt === name);
    return component ? Response.json({ wasmSha256: component.sha256 }) : new Response(null, { status: 404 });
  });
  try {
    const bases = Object.fromEntries(components.map(row => [row.id, row.factory]));
    const modulePath = join(dir, "bridge.mjs");
    await writeFile(modulePath, pluginComponentBridgeSource(components[0]!.factory, bases, "per-factory"));
    await writeFile(join(dir, "🟨️.js"), "export const createActorHost = () => ({});");
    for (const row of components) {
      expect(browserFactoryReceiptFileV1(row.factory)).toBe(row.receipt);
      const core = JSON.stringify(row.factory + ".core.wasm");
      await writeFile(join(dir, row.factory + ".js"), `export async function instantiate(request) { await request(${core}); throw Error("factory exercised"); }`);
    }
    const { createActorApi } = await import(pathToFileURL(modulePath).href);
    for (const row of [...components, components[0]!]) {
      const requests: URL[] = [];
      const core = async (value: string) => { requests.push(new URL(value)); };
      await expect(createActorApi("test", 1n, {}, () => 0, {}, core, row.id)).rejects.toThrow("factory exercised");
      expect(requests.map(url => [url.pathname.split("/").at(-1), url.searchParams.get("h")])).toEqual([[row.factory + ".core.wasm", row.key]]);
    }
    expect(seen).toEqual(components.map(row => row.receipt));
    expect(() => browserFactoryReceiptFileV1("../escaped")).toThrow("Canonical browser factory base required");
  } finally {
    fetcher.mockRestore();
    await rm(dir, { recursive: true, force: true });
  }
});
