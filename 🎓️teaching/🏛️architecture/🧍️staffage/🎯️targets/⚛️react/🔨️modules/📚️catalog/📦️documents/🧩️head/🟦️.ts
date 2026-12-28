/** 🧩️ Loads the direct-model header and its independently addressed volume parts. */
import type { Asset, CategoryEntry, ManifestEntry, Revision, Slug } from "@teaching/staffage";
import type { StaffageHeadPayload } from "../../../../🌐️vite/🟦️.ts";
import { indexedAsset, ensureAssetVolumes } from "../../🧩️parts/🧱️asset.ts";
import { fetchVolumePart } from "../../🧩️parts/📡️fetch.ts";
import { loadValidator, verdicts } from "../../🩺️verdicts/🟦️.ts";

type HeadModule = { readonly default: StaffageHeadPayload; readonly volumeUrls: Readonly<Record<string, string>> };
/** 🧾️ A direct asset with the authoritative manifest row carried by its head. */
export type IndexedDocument = { readonly asset: Asset; readonly revision: Revision; readonly entry?: ManifestEntry; readonly category?: CategoryEntry };
const heads = import.meta.glob<HeadModule>(["../../../../../../🗂️catalog/*/*/🔣️.json", "!../../../../../../🗂️catalog/🎭️styles/*/🔣️.json"], { query: "?staffage-asset-head" });
const stripped = (text: string): string => text.replaceAll("️", "");
let byFolder: Map<string, Map<string, string>> | undefined;
const decoded = new Map<string, Promise<IndexedDocument>>();
const speculative = new Set<string>();
const CAPACITY = 6;

/** 🔎️ Finds the exact asset in its category folder, never in another category. */
export function headFor(entry: Pick<CategoryEntry, "folder">, id: Slug): string | undefined {
  if (byFolder === undefined) {
    byFolder = new Map();
    for (const path of Object.keys(heads).sort()) {
      const [folder, asset] = path.split("/").slice(-3, -1);
      const key = stripped(folder!);
      const members = byFolder.get(key) ?? new Map<string, string>();
      members.set(asset!.replace(/^[^a-z]+/u, ""), path);
      byFolder.set(key, members);
    }
  }
  return byFolder.get(stripped(entry.folder))?.get(id);
}

/** 📥️ Shares the head read and preserves caller-specific cancellation and retry. */
export async function readIndexedDocument(key: string, signal?: AbortSignal, warm = false): Promise<IndexedDocument> {
  signal?.throwIfAborted();
  if (!warm) speculative.delete(key);
  let reading = decoded.get(key);
  if (reading === undefined) {
    const load = heads[key];
    if (load === undefined) throw new Error("Unknown indexed asset");
    reading = load().then(async ({ default: payload, volumeUrls }) => {
      const asset = indexedAsset(payload, async (_revision, scale, control) => {
        const url = volumeUrls[String(scale)];
        if (url === undefined) throw new Error(`Missing volume URL for 1:${scale}`);
        return fetchVolumePart(url, control);
      });
      if (payload.issues === undefined && payload.findings === undefined) {
        await ensureAssetVolumes(asset, payload.index.volumes.filter((volume) => volume.status === "authored").map((volume) => volume.denominator));
        verdicts.set(asset, (await loadValidator()).validateAsset(asset));
      } else verdicts.set(asset, payload.issues ?? payload.findings!);
      return { asset, revision: payload.index.revision as Revision, ...(payload.entry === undefined ? {} : { entry: payload.entry }), ...(payload.category === undefined ? {} : { category: payload.category }) };
    });
    decoded.set(key, reading);
    if (warm) {
      speculative.add(key);
      if (speculative.size > CAPACITY) {
        const oldest = speculative.values().next().value!;
        speculative.delete(oldest);
        decoded.delete(oldest);
      }
    }
    reading.catch(() => { if (decoded.get(key) === reading) { decoded.delete(key); speculative.delete(key); } });
  }
  const result = await reading;
  signal?.throwIfAborted();
  return result;
}
