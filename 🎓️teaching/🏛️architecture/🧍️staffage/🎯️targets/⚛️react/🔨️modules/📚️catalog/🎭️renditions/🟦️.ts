/** 🎭️ Indexes and loads the alternate catalog styles when a view needs them. */
import type { CategoryEntry, Slug, StyleId } from "@teaching/staffage";
import { renditionKey, type RenditionFile } from "../../🎭️styles/🟦️.ts";
import { unpackRendition, type PackedRendition } from "../🗜️payload/🟦️.ts";

const documents = import.meta.glob<PackedRendition>("../../../../../🗂️catalog/*/*/🎭️styles/*/🔣️.json", { query: "?staffage-rendition", import: "default" });
const byKey = new Map<string, () => Promise<PackedRendition>>();
const available = new Map<Slug, StyleId[]>();
const decoding = new Map<string, Promise<RenditionFile>>();

for (const [path, load] of Object.entries(documents)) {
  const parts = path.replaceAll("️", "").split("/");
  const asset = parts.at(-4)!.replace(/^[^a-z]+/u, "");
  const style = parts.at(-2)! as StyleId;
  const styles = available.get(asset) ?? [];
  styles.push(style);
  available.set(asset, styles);
  byKey.set(`${parts.at(-5)}/${renditionKey(asset, style)}`, load);
}

/** 🗂️ Lists the alternate styles present in the shipped catalog. */
export const availableRenditions: ReadonlyMap<Slug, readonly StyleId[]> = available;

/** 📥️ Decodes a rendition once and releases failed reads for retry. */
export async function readRendition(entry: CategoryEntry, asset: Slug, style: StyleId, signal?: AbortSignal): Promise<RenditionFile | null> {
  signal?.throwIfAborted();
  const key = `${entry.folder.replaceAll("️", "")}/${renditionKey(asset, style)}`;
  const load = byKey.get(key);
  if (!load) return null;
  let reading = decoding.get(key);
  if (!reading) {
    reading = load().then(unpackRendition);
    decoding.set(key, reading);
    const pending = reading;
    void pending.catch(() => { if (decoding.get(key) === pending) decoding.delete(key); });
  }
  const rendition = await reading;
  signal?.throwIfAborted();
  return rendition;
}
