import { deflateSync } from "node:zlib";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it, vi } from "vitest";
import type { Manifest } from "@teaching/staffage";
import { staffageAssetPayload } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🌐️vite/🟦️.ts";
import { volumeIndexOf, volumePartOf } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🌐️vite/🧩️parts/🟦️.ts";
import { bundledCatalog, CatalogStore } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/📚️catalog/🟦️.ts";
import { indexedAsset, ensureAssetVolumes } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/📚️catalog/🧩️parts/🧱️asset.ts";
import { verdicts } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/📚️catalog/🩺️verdicts/🟦️.ts";

const root = "🎓️teaching/🏛️architecture/🧍️staffage";
const manifest = JSON.parse(readFileSync(resolve(root, "🗂️catalog/🔣️.json"), "utf8")) as Manifest;
const entry = manifest.entries.find((item) => item.id === "walking-commuter")!;
const category = manifest.categories.find((item) => item.id === entry.category)!;
const payload = staffageAssetPayload(resolve(root, "🧫️fixtures/👤️sample-figure/🔣️.json"));
const header = deflateSync(payload.json.slice(0, payload.volumeIndex!.headerEnd) + "}").toString("base64");

describe("early selected volume", () => {
  it("starts only the selected scale before the viewer and shares its in-flight read", async () => {
    let release!: () => void;
    const gate = new Promise<void>((resolve) => { release = resolve; });
    const source = vi.fn(async (_revision, scale) => { await gate; return volumePartOf(payload, scale); });
    const asset = indexedAsset({ header, index: volumeIndexOf(payload) }, source);
    Object.assign(asset, { id: entry.id, category: entry.category });
    verdicts.set(asset, []);
    const direct = vi.spyOn(bundledCatalog, "direct").mockResolvedValue({ asset, entry, category });
    const manifestRead = vi.spyOn(bundledCatalog, "manifest");
    try {
      const store = new CatalogStore(bundledCatalog);
      const controller = new AbortController();
      await store.loadDirect(category.id, entry.id, controller.signal, true, 100);
      await vi.waitFor(() => expect(source).toHaveBeenCalledOnce());
      expect(source.mock.calls[0]![1]).toBe(100);
      const viewer = ensureAssetVolumes(asset, [100]);
      release();
      await viewer;
      expect(source).toHaveBeenCalledOnce();
      expect(manifestRead).not.toHaveBeenCalled();
      controller.abort();
    } finally { direct.mockRestore(); manifestRead.mockRestore(); }
  });

  it("withdraws a cancelled route read and lets a later viewer retry", async () => {
    let cancelled = false;
    const source = vi.fn((_revision, scale, control) => {
      if (cancelled) return Promise.resolve(volumePartOf(payload, scale));
      return new Promise<never>((_resolve, reject) => control!.signal!.addEventListener("abort", () => { cancelled = true; reject(control!.signal!.reason); }, { once: true }));
    });
    const asset = indexedAsset({ header, index: volumeIndexOf(payload) }, source);
    Object.assign(asset, { id: entry.id, category: entry.category });
    verdicts.set(asset, []);
    const direct = vi.spyOn(bundledCatalog, "direct").mockResolvedValue({ asset, entry, category });
    try {
      const store = new CatalogStore(bundledCatalog);
      const controller = new AbortController();
      await store.loadDirect(category.id, entry.id, controller.signal, true, 100);
      await vi.waitFor(() => expect(source).toHaveBeenCalledOnce());
      controller.abort();
      await vi.waitFor(() => expect(cancelled).toBe(true));
      await ensureAssetVolumes(asset, [100]);
      expect(source).toHaveBeenCalledTimes(2);
    } finally { direct.mockRestore(); }
  });

  it("keeps the viewer read alive when the early route reader leaves", async () => {
    let release!: () => void;
    const gate = new Promise<void>((resolve) => { release = resolve; });
    let aborted = false;
    const source = vi.fn(async (_revision, scale, control) => {
      control!.signal!.addEventListener("abort", () => { aborted = true; }, { once: true });
      await gate;
      return volumePartOf(payload, scale);
    });
    const asset = indexedAsset({ header, index: volumeIndexOf(payload) }, source);
    Object.assign(asset, { id: entry.id, category: entry.category });
    verdicts.set(asset, []);
    const direct = vi.spyOn(bundledCatalog, "direct").mockResolvedValue({ asset, entry, category });
    try {
      const controller = new AbortController();
      await new CatalogStore(bundledCatalog).loadDirect(category.id, entry.id, controller.signal, true, 100);
      await vi.waitFor(() => expect(source).toHaveBeenCalledOnce());
      const viewer = ensureAssetVolumes(asset, [100]);
      controller.abort();
      expect(aborted).toBe(false);
      release();
      await viewer;
      expect(source).toHaveBeenCalledOnce();
    } finally { direct.mockRestore(); }
  });

  it("leaves a failed speculative transfer retryable by the viewer", async () => {
    const source = vi.fn().mockRejectedValueOnce(new Error("offline")).mockImplementation(async (_revision, scale) => volumePartOf(payload, scale));
    const asset = indexedAsset({ header, index: volumeIndexOf(payload) }, source);
    Object.assign(asset, { id: entry.id, category: entry.category });
    verdicts.set(asset, []);
    const direct = vi.spyOn(bundledCatalog, "direct").mockResolvedValue({ asset, entry, category });
    try {
      await new CatalogStore(bundledCatalog).loadDirect(category.id, entry.id, new AbortController().signal, true, 100);
      await vi.waitFor(() => expect(source).toHaveBeenCalledOnce());
      await new Promise((resolve) => setTimeout(resolve, 0));
      await ensureAssetVolumes(asset, [100]);
      expect(source).toHaveBeenCalledTimes(2);
    } finally { direct.mockRestore(); }
  });

  it("does not warm a substitute for an unavailable scale", async () => {
    const source = vi.fn(async (_revision, scale) => volumePartOf(payload, scale));
    const asset = indexedAsset({ header, index: volumeIndexOf(payload) }, source);
    Object.assign(asset, { id: entry.id, category: entry.category });
    verdicts.set(asset, []);
    const direct = vi.spyOn(bundledCatalog, "direct").mockResolvedValue({ asset, entry, category });
    try {
      await new CatalogStore(bundledCatalog).loadDirect(category.id, entry.id, new AbortController().signal, true, 999);
      await new Promise((resolve) => setTimeout(resolve, 10));
      expect(source).not.toHaveBeenCalled();
    } finally { direct.mockRestore(); }
  });
});
