/** 🚀️ Direct detail promotes the warmed asset and exact metadata without the full manifest.
 * @see ./🥒️.feature */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { deflateSync } from "node:zlib";
import { cleanup, render, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { authoredScales, VIEWS, type Asset, type Manifest } from "@teaching/staffage";
import { bundledCatalog, CatalogStore } from "../../🔨️modules/📚️catalog/🟦️.ts";
import type { VolumePart } from "../../🔨️modules/📚️catalog/🧩️parts/🟦️.ts";
import { assetVolumesReady, indexedAsset } from "../../🔨️modules/📚️catalog/🧩️parts/🧱️asset.ts";
import { translator } from "../../🔨️modules/🌐️i18n/🟦️.ts";
import { ArchiveStore, memoryStorage } from "../../🔨️modules/💾️persistence/🟦️.ts";
import { RowPreview } from "../../🔨️modules/🖼️previews/🟦️.tsx";
import { ArchiveProvider } from "../../🔨️modules/🧭️context/🟦️.tsx";

const manifest = JSON.parse(readFileSync(resolve(import.meta.dirname, "../../../../🗂️catalog/🔣️.json"), "utf8")) as Manifest;
const direct = (store: CatalogStore, category: string, id: string, signal: AbortSignal) => (store as unknown as { loadDirect(category: string, id: string, signal: AbortSignal): Promise<void> }).loadDirect(category, id, signal);
const packed = (value: unknown): string => deflateSync(JSON.stringify(value)).toString("base64");
const modelled = (): { readonly asset: Asset; readonly read: number[] } => {
  const { volumes, ...rest } = (JSON.parse(readFileSync(resolve(import.meta.dirname, "../../../../🧫️fixtures/🚶️reference-walker/🔣️.json"), "utf8")) as Asset);
  const read: number[] = [], revision = `sha256:${"0".repeat(64)}`;
  const payload = { header: packed(rest), index: { revision, volumes: Object.values(volumes).map(({ denominator, status }) => ({ denominator, status })) } };
  const asset = indexedAsset(payload, async (_revision, denominator) => (read.push(denominator), { revision, denominator, codec: "deflate-base64", data: packed(volumes[String(denominator) as keyof typeof volumes]) } satisfies VolumePart));
  return { asset, read };
};
afterEach(cleanup);

describe("direct detail", () => {
  it("opens for a model with volumes a reader can look into before they are loaded", () => {
    const { asset } = modelled();
    const volumes = Object.values(asset.volumes);
    expect(assetVolumesReady(asset, authoredScales(asset.volumes))).toBe(false);
    expect(() => volumes.forEach((volume) => { for (const key in volume) void (volume as unknown as Record<string, unknown>)[key]; })).not.toThrow();
    expect(() => volumes.forEach((volume) => "body" in volume && volume.body)).toThrow(/is not loaded/u);
  });

  it("loads the volumes of a directly opened asset before a tile draws it", async () => {
    const { asset, read } = modelled();
    const store = new CatalogStore(bundledCatalog, () => []);
    const entry = { ...manifest.entries.find((candidate) => candidate.id === "walking-commuter")!, id: asset.id };
    const view = render(<ArchiveProvider language="en" t={translator("en")} catalog={store} store={new ArchiveStore(memoryStorage(), VIEWS)}><RowPreview row={{ entry, status: "ready", asset }} viewpoint="elevation" /></ArchiveProvider>);
    expect(view.container.querySelector("[data-preview]")).toBeNull();
    await waitFor(() => expect(view.container.querySelector("[data-preview]")).not.toBeNull());
    expect([...read].sort((a, b) => a - b)).toEqual(authoredScales(asset.volumes));
    expect(view.container.textContent).not.toContain("is not loaded");
  });

  it("publishes the exact validated asset row before fetching the manifest, then reconciles it", async () => {
    const readManifest = vi.spyOn(bundledCatalog, "manifest");
    const store = new CatalogStore(bundledCatalog, () => []);
    const signal = new AbortController().signal;
    await store.warmAsset("walking-commuter", signal, "humans");
    await direct(store, "humans", "walking-commuter", signal);
    const expected = manifest.entries.find((entry) => entry.id === "walking-commuter")!;
    const row = store.getSnapshot().rows.find((candidate) => candidate.entry.id === expected.id)!;
    expect(row.status).toBe("ready");
    expect(row.entry).toEqual(expected);
    expect(row.asset?.id).toBe(expected.id);
    expect(readManifest).not.toHaveBeenCalled();
    await store.loadAsset(expected, signal);
    expect(store.asset(expected.id)).toBe(row.asset);
    expect(readManifest).not.toHaveBeenCalled();
    await store.loadRenditions(expected, { signal }, "goofy");
    expect(store.getSnapshot().renditions[`${expected.id}/goofy`]?.state).toBe("ready");
    expect(readManifest).not.toHaveBeenCalled();
    await store.loadManifest();
    expect(store.getSnapshot().rows.find((candidate) => candidate.entry.id === expected.id)?.entry).toEqual(expected);
    expect(store.asset(expected.id)).toBe(row.asset);
    readManifest.mockRestore();
  }, 60000);

  it("consults the manifest when no direct document exists", async () => {
    const readManifest = vi.spyOn(bundledCatalog, "manifest");
    const store = new CatalogStore(bundledCatalog, () => []);
    await direct(store, "humans", "not-an-asset", new AbortController().signal);
    expect(readManifest).toHaveBeenCalledOnce();
    expect(store.getSnapshot().manifest).not.toBeNull();
    expect(store.getSnapshot().rows.some((row) => row.entry.id === "not-an-asset")).toBe(false);
    readManifest.mockRestore();
  }, 60000);
  it("does not resolve an asset from another category", async () => {
    const store = new CatalogStore(bundledCatalog, () => []);
    await direct(store, "objects", "walking-commuter", new AbortController().signal);
    expect(store.getSnapshot().manifest).not.toBeNull();
    expect(store.getSnapshot().rows.some((row) => row.entry.category === "objects" && row.entry.id === "walking-commuter")).toBe(false);
  }, 60000);

  it("lets one cancelled direct caller leave another caller's shared read intact", async () => {
    const store = new CatalogStore(bundledCatalog, () => []);
    const first = new AbortController(), second = new AbortController();
    const a = direct(store, "humans", "walking-commuter", first.signal);
    const b = direct(store, "humans", "walking-commuter", second.signal);
    first.abort();
    await Promise.all([a, b]);
    expect(store.getSnapshot().rows.find((row) => row.entry.id === "walking-commuter")?.status).toBe("ready");
  }, 60000);

  it("keeps a custom manifest request alive while another direct caller needs it", async () => {
    const category = manifest.categories.find((entry) => entry.id === "humans")!;
    const loaded = await bundledCatalog.asset!(category, "walking-commuter");
    let release!: () => void;
    const gate = new Promise<void>((resolve) => { release = resolve; });
    const readManifest = vi.fn(async (signal?: AbortSignal) => {
      await Promise.race([gate, new Promise<void>((_resolve, reject) => signal?.addEventListener("abort", () => reject(new DOMException("Aborted", "AbortError")), { once: true }))]);
      return manifest;
    });
    const store = new CatalogStore({ manifest: readManifest, category: async () => null, asset: async () => loaded }, () => []);
    const first = new AbortController(), second = new AbortController();
    const a = direct(store, "humans", "walking-commuter", first.signal);
    const b = direct(store, "humans", "walking-commuter", second.signal);
    first.abort();
    release();
    await Promise.all([a, b]);
    expect(readManifest).toHaveBeenCalledOnce();
    expect(store.getSnapshot().rows.find((row) => row.entry.id === "walking-commuter")?.status).toBe("ready");
  }, 60000);

  it("keeps custom source failures retryable and planned rows missing", async () => {
    const category = manifest.categories.find((entry) => entry.id === "humans")!;
    const loaded = await bundledCatalog.asset!(category, "walking-commuter");
    const read = vi.fn().mockRejectedValueOnce(new Error("offline")).mockResolvedValueOnce(loaded).mockResolvedValue(null);
    const store = new CatalogStore({ manifest: async () => manifest, category: async () => null, asset: read }, () => []);
    const signal = new AbortController().signal;
    await direct(store, "humans", "walking-commuter", signal);
    expect(store.getSnapshot().rows.find((row) => row.entry.id === "walking-commuter")?.status).toBe("failed");
    await direct(store, "humans", "walking-commuter", signal);
    expect(store.getSnapshot().rows.find((row) => row.entry.id === "walking-commuter")?.status).toBe("ready");
    const next = manifest.entries.find((row) => row.category === "humans" && row.id !== "walking-commuter")!;
    await direct(store, "humans", next.id, signal);
    expect(store.getSnapshot().rows.find((row) => row.entry.id === next.id)?.status).toBe("missing");
  }, 60000);

  it("shares bundled fallback asset loading when concurrent direct reads fail", async () => {
    const readDirect = vi.spyOn(bundledCatalog, "direct").mockRejectedValue(new Error("unavailable"));
    const readAsset = vi.spyOn(bundledCatalog, "asset");
    try {
      const store = new CatalogStore(bundledCatalog, () => []);
      await Promise.all([direct(store, "humans", "walking-commuter", new AbortController().signal), direct(store, "humans", "walking-commuter", new AbortController().signal)]);
      expect(readAsset).toHaveBeenCalledOnce();
      expect(store.getSnapshot().rows.find((row) => row.entry.id === "walking-commuter")?.status).toBe("ready");
    } finally { readDirect.mockRestore(); readAsset.mockRestore(); }
  }, 60000);

  it("keeps shared asynchronous validation alive until its last reader leaves", async () => {
    const category = manifest.categories.find((entry) => entry.id === "humans")!;
    const target = manifest.entries.find((entry) => entry.id === "walking-commuter")!;
    const loaded = await bundledCatalog.asset!(category, target.id);
    let release!: () => void;
    const gate = new Promise<void>((resolve) => { release = resolve; });
    let checkSignal: AbortSignal | undefined;
    let finish!: (issues: readonly never[]) => void;
    const store = new CatalogStore({ manifest: async () => manifest, category: async () => null, asset: async () => { await gate; return loaded; } }, (_asset, control) => { checkSignal = control?.signal; return new Promise((resolve) => { finish = resolve; }); });
    const first = new AbortController(), second = new AbortController();
    const a = store.loadAsset(target, first.signal), b = store.loadAsset(target, second.signal);
    release();
    await Promise.all([a, b]);
    expect(checkSignal).toBeDefined();
    first.abort();
    expect(checkSignal!.aborted).toBe(false);
    second.abort();
    expect(checkSignal!.aborted).toBe(true);
    finish([]);
  }, 60000);

  it("restarts withdrawn findings for a reader who joined after acquisition", async () => {
    const category = manifest.categories.find((entry) => entry.id === "humans")!;
    const target = manifest.entries.find((entry) => entry.id === "walking-commuter")!;
    const loaded = await bundledCatalog.asset!(category, target.id);
    const controls: AbortSignal[] = [];
    const store = new CatalogStore({ manifest: async () => manifest, category: async () => null, asset: async () => loaded }, (_asset, control) => {
      controls.push(control!.signal!);
      return new Promise((_resolve, reject) => control!.signal!.addEventListener("abort", () => reject(new DOMException("left", "AbortError")), { once: true }));
    });
    const first = new AbortController(), second = new AbortController();
    await store.loadAsset(target, first.signal);
    await store.loadAsset(target, second.signal);
    expect(controls).toEqual([first.signal]);
    first.abort();
    await vi.waitFor(() => expect(controls).toHaveLength(2));
    expect(controls[1]).toBe(second.signal);
    second.abort();
  }, 60000);

});
