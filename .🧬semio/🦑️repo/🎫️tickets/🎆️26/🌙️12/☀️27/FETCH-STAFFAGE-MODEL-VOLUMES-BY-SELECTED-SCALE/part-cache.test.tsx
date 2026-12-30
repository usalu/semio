// @vitest-environment node
import { deflateSync, inflateSync } from "node:zlib";
import { describe, expect, it, vi } from "vitest";
import { VolumePartCache } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/📚️catalog/🧩️parts/🟦️.ts";

const revision = `sha256:${"a".repeat(64)}`;
const volume = { status: "authored", denominator: 100, body: [{ id: "body", kind: "box", size: [1, 2, 3] }], thermal: [], structure: [] };
const part = { revision, denominator: 100, codec: "deflate-base64" as const, data: deflateSync(JSON.stringify(volume)).toString("base64") };

describe("revision-bound volume transfers", () => {
  it("round-trips the independently compressed volume and shares one transfer", async () => {
    let release!: () => void;
    const gate = new Promise<void>((resolve) => { release = resolve; });
    const source = vi.fn(async (_revision, _scale, control) => { control.progress(0.25); await gate; control.progress(0.8); return part; });
    const cache = new VolumePartCache(source);
    const first = new AbortController(), second = new AbortController(), progress: number[] = [];
    const a = cache.read(revision, 100, { signal: first.signal }), b = cache.read(revision, 100, { signal: second.signal, progress: (fraction) => progress.push(fraction) });
    await Promise.resolve();
    first.abort();
    await expect(a).rejects.toMatchObject({ name: "AbortError" });
    release();
    const result = await b;
    expect(source).toHaveBeenCalledOnce();
    expect(JSON.parse(inflateSync(Buffer.from(result.data, "base64")).toString())).toEqual(volume);
    expect(progress).toEqual([0, 0.25, 0.8, 1]);
    expect(await cache.read(revision, 100)).toBe(result);
    expect(source).toHaveBeenCalledOnce();
  });

  it("does not start a transfer abandoned synchronously", async () => {
    const source = vi.fn(async () => part);
    const cache = new VolumePartCache(source), controller = new AbortController();
    const pending = cache.read(revision, 100, { signal: controller.signal });
    controller.abort();
    await expect(pending).rejects.toMatchObject({ name: "AbortError" });
    await Promise.resolve();
    expect(source).not.toHaveBeenCalled();
  });

  it("rejects stale parts and retries failures instead of caching them", async () => {
    const source = vi.fn().mockResolvedValueOnce({ ...part, revision: `sha256:${"b".repeat(64)}` }).mockResolvedValueOnce(part);
    const cache = new VolumePartCache(source);
    await expect(cache.read(revision, 100)).rejects.toThrow(/revision and scale/u);
    expect(await cache.read(revision, 100)).toEqual(part);
    expect(source).toHaveBeenCalledTimes(2);
  });
  it("rejects corrupted compressed volume bytes and allows a clean retry", async () => {
    const source = vi.fn().mockResolvedValueOnce({ ...part, data: btoa("broken") }).mockResolvedValueOnce(part);
    const cache = new VolumePartCache(source);
    await expect(cache.read(revision, 100)).rejects.toThrow();
    expect(await cache.read(revision, 100)).toEqual(part);
    expect(source).toHaveBeenCalledTimes(2);
  });

});

it("reports identity transfer progress and rejects failed responses", async () => {
  const { fetchVolumePart } = await import("../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/📚️catalog/🧩️parts/📡️fetch.ts");
  const bytes = new TextEncoder().encode(JSON.stringify(part));
  const fetcher = vi.fn(async () => new Response(new ReadableStream({ start(controller) { controller.enqueue(bytes.slice(0, 7)); controller.enqueue(bytes.slice(7)); controller.close(); } }), { status: 200, headers: { "content-length": String(bytes.length) } }));
  vi.stubGlobal("fetch", fetcher);
  try {
    const progress: number[] = [];
    await expect(fetchVolumePart("/volume", { progress: (fraction) => progress.push(fraction) })).resolves.toEqual(part);
    expect(progress[0]).toBeGreaterThan(0);
    expect(progress.at(-1)).toBe(0.99);
    fetcher.mockResolvedValueOnce(new Response(null, { status: 404 }));
    await expect(fetchVolumePart("/missing")).rejects.toThrow(/404/u);
  } finally { vi.unstubAllGlobals(); }
});

it("decodes the exact authored fixture through the independent zlib encoder", async () => {
  const { readFileSync } = await import("node:fs");
  const { resolve } = await import("node:path");
  const { volumeOfPart } = await import("../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/📚️catalog/🧩️parts/🟦️.ts");
  const file = resolve(process.cwd(), "🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/👤️sample-figure/🔣️.json");
  const authored = JSON.parse(readFileSync(file, "utf8")).asset.volumes["100"];
  const encoded = { ...part, data: deflateSync(JSON.stringify(authored)).toString("base64") };
  const cache = new VolumePartCache(async () => encoded);
  expect(volumeOfPart(await cache.read(revision, 100))).toEqual(authored);
});

it("indexes an authored asset without embedding its volumes in the header", async () => {
  const { resolve } = await import("node:path");
  const { staffageAssetPayload } = await import("../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🌐️vite/🟦️.ts");
  const { volumeIndexOf, volumePartOf } = await import("../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🌐️vite/🧩️parts/🟦️.ts");
  const file = resolve(process.cwd(), "🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/👤️sample-figure/🔣️.json");
  const payload = staffageAssetPayload(file), index = volumeIndexOf(payload);
  expect(index.revision).toBe(payload.revision);
  expect(index.volumes.map((entry) => entry.denominator)).toEqual([50, 100, 200, 500]);
  expect(index.volumes.every((entry) => entry.status === "authored")).toBe(true);
  const raw = JSON.parse(payload.json);
  const encoded = volumePartOf(payload, 100);
  expect(JSON.parse(inflateSync(Buffer.from(encoded.data, "base64")).toString())).toEqual(raw.volumes["100"]);
  expect(JSON.stringify(index)).not.toContain('"body"');
});

it("retains every drawing in the independently decoded indexed header", async () => {
  const { resolve } = await import("node:path");
  const { staffageAssetPayload } = await import("../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🌐️vite/🟦️.ts");
  const { volumeHeadOf } = await import("../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🌐️vite/🧩️parts/🟦️.ts");
  const payload = staffageAssetPayload(resolve(process.cwd(), "🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/👤️sample-figure/🔣️.json"));
  const result = volumeHeadOf(payload);
  const header = JSON.parse(inflateSync(Buffer.from(result.header, "base64")).toString());
  for (const [scale, encoded] of Object.entries(result.drawings)) header.representations[scale].geometry = JSON.parse(inflateSync(Buffer.from(encoded, "base64")).toString());
  const { volumes, ...expected } = JSON.parse(payload.json);
  expect(header).toEqual(expected);
  expect(result.index.volumes).toHaveLength(Object.keys(volumes).length);
});

it("emits independent hashed volume documents through Vite's deferred build", async () => {
  const { build } = await import("vite");
  const { mkdirSync, writeFileSync } = await import("node:fs");
  const { resolve } = await import("node:path");
  const { staffageAssetVitePlugin } = await import("../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🌐️vite/🟦️.ts");
  const root = resolve(process.cwd(), ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FETCH-STAFFAGE-MODEL-VOLUMES-BY-SELECTED-SCALE/🗑️generated");
  const fixture = resolve(process.cwd(), "🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/👤️sample-figure/🔣️.json");
  mkdirSync(root, { recursive: true });
  const entry = resolve(root, "entry.js");
  writeFileSync(entry, `import * as head from ${JSON.stringify(fixture + "?staffage-asset-head")}; globalThis.testHead = head;`);
  const result = await build({ configFile: false, envFile: false, root, cacheDir: resolve(root, "vite"), logLevel: "silent", plugins: [staffageAssetVitePlugin(false, { threads: 1, deferred: true }) as never], build: { write: false, minify: false, target: "esnext", reportCompressedSize: false, rollupOptions: { input: entry } } });
  const outputs = (Array.isArray(result) ? result : [result]).flatMap((bundle) => "output" in bundle ? bundle.output : []);
  const parts = outputs.filter((item) => item.type === "asset" && item.fileName.includes("staffage-volume"));
  expect(parts).toHaveLength(4);
  const decoded = parts.map((item) => JSON.parse(String(item.source)));
  expect(decoded.map((item) => item.denominator).sort((a, b) => a - b)).toEqual([50, 100, 200, 500]);
  const fixtureVolume = JSON.parse((await import("node:fs")).readFileSync(fixture, "utf8")).asset.volumes["100"];
  expect(JSON.parse(inflateSync(Buffer.from(decoded.find((item) => item.denominator === 100).data, "base64")).toString())).toEqual(fixtureVolume);
  expect(outputs.every((item) => item.type !== "chunk" || !item.code.includes("STAFFAGE_DEFERRED:"))).toBe(true);
}, 90000);

it("atomically swaps deferred part documents on disk without leaving markers", async () => {
  const { build } = await import("vite");
  const { readdirSync, readFileSync } = await import("node:fs");
  const { resolve } = await import("node:path");
  const { staffageAssetVitePlugin, STAFFAGE_UNFINISHED_MARK } = await import("../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🌐️vite/🟦️.ts");
  const root = resolve(process.cwd(), ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FETCH-STAFFAGE-MODEL-VOLUMES-BY-SELECTED-SCALE/🗑️generated");
  const outDir = resolve(root, "built");
  await build({ configFile: false, envFile: false, root, cacheDir: resolve(root, "vite"), logLevel: "silent", plugins: [staffageAssetVitePlugin(false, { threads: 1, deferred: true }) as never], build: { write: true, outDir, emptyOutDir: true, minify: false, target: "esnext", reportCompressedSize: false, rollupOptions: { input: resolve(root, "entry.js") } } });
  const files = readdirSync(resolve(outDir, "assets")).filter((name) => name.includes("staffage-volume"));
  expect(files).toHaveLength(4);
  for (const file of files) expect(JSON.parse(readFileSync(resolve(outDir, "assets", file), "utf8")).revision).toMatch(/^sha256:/u);
  expect(readdirSync(outDir)).not.toContain(STAFFAGE_UNFINISHED_MARK);
}, 90000);
