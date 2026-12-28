/** 📦️ The on-demand index and decoding of bundled asset documents. */
import type { Asset, CategoryEntry, ManifestEntry, Revision, Slug } from "@teaching/staffage";
import type { StaffageServedPayload } from "../../../🌐️vite/🟦️.ts";
import { unpackAsset } from "../🗜️payload/🟦️.ts";
import { loadValidator, verdicts } from "../🩺️verdicts/🟦️.ts";

const documents = import.meta.glob<StaffageServedPayload>(["../../../../../🗂️catalog/*/*/🔣️.json", "!../../../../../🗂️catalog/🎭️styles/*/🔣️.json"], { query: "?staffage-asset", import: "default" });
const stripSelectors = (path: string): string => path.replaceAll("️", "");
let documentsByFolder: Map<string, Map<Slug, string>> | undefined;

export function documentsFor(entry: Pick<CategoryEntry, "folder">): ReadonlyMap<Slug, string> | undefined {
  if (documentsByFolder === undefined) {
    documentsByFolder = new Map();
    for (const path of Object.keys(documents).sort()) {
      const [folder, asset] = path.split("/").slice(-3, -1);
      const key = stripSelectors(folder!);
      const entries = documentsByFolder.get(key) ?? new Map<Slug, string>();
      entries.set(asset!.replace(/^[^a-z]+/u, ""), path);
      documentsByFolder.set(key, entries);
    }
  }
  return documentsByFolder.get(stripSelectors(entry.folder));
}

type DecodedDocument = { readonly asset: Asset; readonly revision: Revision; readonly entry?: ManifestEntry; readonly category?: CategoryEntry };
const decoded = new Map<string, Promise<DecodedDocument>>();
const speculativeDocuments = new Set<string>();
const SPECULATIVE_DOCUMENTS = 6;

export async function readDocument(key: string, signal?: AbortSignal, speculative = false): Promise<DecodedDocument> {
  signal?.throwIfAborted();
  if (!speculative) speculativeDocuments.delete(key);
  let reading = decoded.get(key);
  if (reading === undefined) {
    reading = documents[key]!().then(decodeDocument);
    decoded.set(key, reading);
    if (speculative) {
      speculativeDocuments.add(key);
      if (speculativeDocuments.size > SPECULATIVE_DOCUMENTS) {
        const oldest = speculativeDocuments.values().next().value!;
        speculativeDocuments.delete(oldest);
        decoded.delete(oldest);
      }
    }
    reading.catch(() => {
      if (decoded.get(key) !== reading) return;
      speculativeDocuments.delete(key);
      decoded.delete(key);
    });
  }
  const document = await reading;
  signal?.throwIfAborted();
  return document;
}

async function decodeDocument(payload: StaffageServedPayload): Promise<DecodedDocument> {
  const asset = unpackAsset(payload);
  verdicts.set(asset, payload.issues ?? payload.findings ?? (await loadValidator()).validateAsset(asset));
  return { asset, revision: payload.revision as Revision, ...(payload.entry === undefined ? {} : { entry: payload.entry }), ...(payload.category === undefined ? {} : { category: payload.category }) };
}

