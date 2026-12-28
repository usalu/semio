/** 🗜️ A catalog asset file ships as compact JSON with a precomputed revision that equals the revision of its authored text.
 * @see ./🥒️.feature — the scenarios */
import { createHash } from "node:crypto";
import { inflateSync } from "node:zlib";
import { readFileSync, readdirSync } from "node:fs";
import { basename, dirname, resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { revisionOfText, validateAsset } from "@teaching/staffage";
import { staffageAssetPayload, staffageAssetVitePlugin, type StaffageServedPayload } from "../../🌐️vite/🟦️.ts";
import { unpackRendition, type PackedRendition } from "../../🔨️modules/📚️catalog/🗜️payload/🟦️.ts";
import { bundledCatalog } from "../../🔨️modules/📚️catalog/🟦️.ts";

const catalog = resolve(import.meta.dirname, "../../../../🗂️catalog");
const assetFiles = readdirSync(catalog, { withFileTypes: true }).flatMap((group) => (group.isDirectory() && group.name !== "🎭️styles" ? readdirSync(resolve(catalog, group.name), { withFileTypes: true }).filter((item) => item.isDirectory()).map((item) => resolve(catalog, group.name, item.name, "🔣️.json")) : []));
const file = assetFiles.find(path => basename(dirname(path)) === "toaster")!;
const slug = basename(dirname(file));
const resolver = { resolve: async () => null };
const served = import.meta.glob<StaffageServedPayload>("../../../../🗂️catalog/*/*/🔣️.json", { query: "?staffage-asset", import: "default" });
const renditions = import.meta.glob<PackedRendition>("../../../../🗂️catalog/👤️humans/walking-commuter/🎭️styles/goofy/🔣️.json", { query: "?staffage-rendition", import: "default" });
const manifests = import.meta.glob<PackedRendition>("../../../../🗂️catalog/🔣️.json", { query: "?staffage-manifest", import: "default" });

describe("catalog payload", () => {
  it("ships the revision of the authored text", () => {
    const text = readFileSync(file, "utf8");
    expect(staffageAssetPayload(file).revision).toBe(revisionOfText(text));
    expect(staffageAssetPayload(file).revision).toBe(`sha256:${createHash("sha256").update(text.replaceAll("\r\n", "\n")).digest("hex")}`);
  });

  it("ships the authored asset as compact json", () => {
    const text = readFileSync(file, "utf8");
    const { json } = staffageAssetPayload(file);
    expect(JSON.parse(json)).toEqual((JSON.parse(text) as { asset: unknown }).asset);
    expect(json).not.toMatch(/\n\s/u);
    expect(json.length).toBeLessThan(text.length);
  });

  it("indexes each exact volume within the compact document", () => {
    const payload = staffageAssetPayload(file);
    const reference = JSON.parse(readFileSync(file, "utf8")).asset;
    const { volumes, ...header } = reference;
    const index = payload.volumeIndex!;
    expect(JSON.parse(payload.json.slice(0, index.headerEnd) + "}")).toEqual(header);
    expect(Object.keys(index.ranges)).toEqual(Object.keys(volumes));
    for (const [scale, [start, end]] of Object.entries(index.ranges)) {
      expect(JSON.parse(payload.json.slice(start, end))).toEqual(volumes[scale]);
    }
  });

  it("serves every asset file through the plugin to the importer", async () => {
    const keys = Object.keys(served);
    expect(keys.length).toBeGreaterThan(0);
    const module = await served[keys.find((key) => key.includes(slug))!]!();
    const payload = staffageAssetPayload(file);
    expect(module.revision).toBe(payload.revision);
    expect("header" in module).toBe(true);
    expect(module.volumeIndex).toEqual(payload.volumeIndex);
    const header = JSON.parse(inflateSync(Buffer.from(module.header, "base64")).toString("utf8"));
    const volumes = Object.fromEntries(Object.entries(module.scales!).map(([scale, bytes]) => [
      scale, JSON.parse(inflateSync(Buffer.from(bytes, "base64")).toString("utf8")),
    ]));
    for (const [scale, packed] of Object.entries(module.drawings!)) {
      expect(header.representations[scale]).not.toHaveProperty("geometry");
      header.representations[scale].geometry = JSON.parse(inflateSync(Buffer.from(packed, "base64")).toString("utf8"));
    }
    expect({ ...header, volumes }).toEqual(JSON.parse(payload.json));
    expect(module.issues).toEqual(validateAsset(JSON.parse(payload.json)));
    const authoredManifest = JSON.parse(readFileSync(resolve(catalog, "🔣️.json"), "utf8"));
    expect(module.entry).toEqual(authoredManifest.entries.find((entry: { id: string }) => entry.id === slug));
    expect(module.category).toEqual(authoredManifest.categories.find((category: { id: string }) => category.id === module.entry?.category));
  });

  it("watches the asset file behind the served module", () => {
    const watched: string[] = [];
    const plugin = staffageAssetVitePlugin();
    const id = plugin.resolveId?.call(resolver, `../${basename(dirname(file))}/🔣️.json?staffage-asset`, resolve(dirname(file), "x.ts")) as string;
    (plugin.load as (this: { addWatchFile: (file: string) => void }, id: string) => unknown).call({ addWatchFile: (path) => watched.push(path) }, id);
    expect(watched).toEqual([file, resolve(catalog, "🔣️.json")]);
  });

  it("round-trips an independently compressed style rendition", async () => {
    const [load] = Object.values(renditions);
    const module = await load!();
    const authored = JSON.parse(readFileSync(resolve(catalog, "👤️humans/walking-commuter/🎭️styles/goofy/🔣️.json"), "utf8"));
    expect(module.codec).toBe("deflate-base64");
    expect(JSON.parse(inflateSync(Buffer.from(module.data, "base64")).toString("utf8"))).toEqual(authored);
    await expect(unpackRendition(module)).resolves.toEqual(authored);
  });

  it("round-trips the compressed startup manifest without dropping catalog data", async () => {
    const [load] = Object.values(manifests);
    const payload = await load!();
    const authored = JSON.parse(readFileSync(resolve(catalog, "🔣️.json"), "utf8"));
    expect(payload.codec).toBe("deflate-base64");
    expect(payload.data.length).toBeLessThan(JSON.stringify(authored).length / 2);
    expect(JSON.parse(inflateSync(Buffer.from(payload.data, "base64")).toString("utf8"))).toEqual(authored);
    await expect(bundledCatalog.manifest()).resolves.toEqual(authored);
  });

  it("leaves other imports to Vite", () => {
    const plugin = staffageAssetVitePlugin();
    expect(plugin.resolveId?.call(resolver, "./x.json", "/a/b.ts")).toBeNull();
    expect(plugin.load?.("/a/x.json")).toBeNull();
  });
});
