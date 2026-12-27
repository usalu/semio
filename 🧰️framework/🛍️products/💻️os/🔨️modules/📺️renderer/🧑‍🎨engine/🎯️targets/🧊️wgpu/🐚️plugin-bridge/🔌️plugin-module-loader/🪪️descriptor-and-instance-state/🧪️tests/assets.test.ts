import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { renderTextFontsFixtureUrl } from "@semio-tech/ui/testing/fixtures";
import { ActivationRegistry } from "../../../../../../../../../../../🔨️modules/🎠️kernel/🎛️activation-registry/🟦️.ts";
import { fetchPackageAssets, PACKAGE_ASSET_DIRECTORIES, PACKAGE_ASSET_ROUTE } from "../../../../../../../../../../../🔨️modules/🎠️kernel/📦️package-assets/🟦️.ts";
import { loadProductFunctionsSyncV1 } from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧩️extracted-function/🟦️.ts";

test("WGPU admission mounts authenticated package fonts into instance-open", async () => {
  const fixture = JSON.parse(readFileSync(renderTextFontsFixtureUrl, "utf8")) as { fonts: { assetPath: string; byteLength: number; sha256: string }[] };
  const declared = fixture.fonts.map(font => ({ name: PACKAGE_ASSET_DIRECTORIES[0] + "/" + font.assetPath, sizeBytes: font.byteLength, sha256: font.sha256 }));
  const calls: unknown[][] = [];
  const client = { activate: async (...args: unknown[]) => { calls.push(args); } };
  const fetcher = async (rows: typeof declared) => fetchPackageAssets(rows, "https://example.test/", async url => {
    const relative = decodeURIComponent(new URL(url).pathname).slice(PACKAGE_ASSET_ROUTE.length + 1);
    return new Response(readFileSync(join(process.cwd(), relative)));
  }, async bytes => createHash("sha256").update(new Uint8Array(bytes)).digest("hex"));
  const registry = new ActivationRegistry({ shardClient: client as never, defaultBudget: {} as never, fetchAssets: async () => [], fetchPackageAssets: fetcher, maxResidentActors: 2 });
  const acquire = loadProductFunctionsSyncV1(new URL("../🟦️.ts", import.meta.url), ["acquirePluginDescriptor"], { getActivationRegistry: () => registry, getShardClient: () => client, contributionManifests: new Map() }).acquirePluginDescriptor as (value: unknown) => Promise<{ publish(): void }>;
  const descriptor = { manifest: { pluginId: "layout", apps: [] }, packageId: "layout-package", componentSha256: "a".repeat(64), assets: declared };
  const prepared = await acquire({ pluginId: "layout", moduleUrl: "https://example.test/layout/actor.js", admittedDescriptor: descriptor, signal: undefined });
  prepared.publish();
  await registry.activate("layout", "layout#1", "manual");
  const assets = calls[0]![4] as readonly [string, ArrayBuffer][];
  expect(assets.map(([name]) => name)).toEqual(declared.map(row => row.name));
  expect(assets).toHaveLength(15);
  for (let i = 0; i < assets.length; i++) expect(createHash("sha256").update(new Uint8Array(assets[i]![1])).digest("hex")).toBe(declared[i]!.sha256);
  const source = readFileSync(new URL("../../../../../../../../🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🔌️actor-loading-and-replies/🟦️.ts", import.meta.url), "utf8").replaceAll("\r\n", "\n");
  const start = source.indexOf("function spliceInstanceOpenAssets(");
  const end = source.indexOf("\n}\n", start) + 3;
  const splice = new Function(source.slice(start, end) + "; return spliceInstanceOpenAssets;")() as (entry: { pendingAssets: unknown[] }, events: unknown[]) => { payload: { assets: unknown[] } }[];
  const opened = splice({ pendingAssets: [...assets] }, [{ kind: "instance-open", payload: { assets: [] } }]);
  expect(opened[0]!.payload.assets).toEqual(assets);
});
