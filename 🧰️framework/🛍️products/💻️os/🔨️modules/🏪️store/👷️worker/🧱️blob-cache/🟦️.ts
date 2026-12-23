import { fetchWithTimeout } from "@semio-tech/framework";
import { blake3Hex } from "@semio-tech/framework-hash";
import { BLOB_FETCH_TIMEOUT_MS } from "../⚙️constants/🟦️.ts";
import type { BinaryFetchTimeoutResponse } from "../📁️folder/✍️write/🟦️.ts";
import { BlobStoreFault, browserBlobStore } from "./🗄️store/🟦️.ts";

/** 📦️ Must match `framework/os/core/js/index.ts`'s `BLOB_ENDPOINT_PATH`. A hub-backed fallback
 * (for documents synced through a hub rather than a dev folder) is 0G's job once that route exists —
 * this worker only ever talks to the dev middleware today. */
const BLOB_ENDPOINT_PATH = "/semio-blob";

const blobStore = browserBlobStore({ factory: globalThis.indexedDB });

/** 📥️ Reads a blob by hash from the local store, falling back to the dev server's `GET ${BLOB_ENDPOINT_PATH}/:hash` and
 * caching what it returns once its address is verified. A full cache does not fail the read. */
async function getCachedBlob(hash: string): Promise<{ bytes: Uint8Array; mediaType: string } | null> {
  const local = await blobStore.get(hash);
  if (local) return { bytes: local.bytes, mediaType: local.mediaType };
  const response = (await fetchWithTimeout(`${BLOB_ENDPOINT_PATH}/${encodeURIComponent(hash)}`, undefined, { timeoutMs: BLOB_FETCH_TIMEOUT_MS })) as BinaryFetchTimeoutResponse;
  if (response.status === 404) return null;
  if (!response.ok) throw new Error(`blob fetch failed (${response.status})`);
  const mediaType = response.headers.get("content-type") ?? "application/octet-stream";
  const bytes = new Uint8Array(await response.arrayBuffer());
  if (blake3Hex(bytes) !== hash) throw new BlobStoreFault("blob.hash-mismatch", hash);
  await blobStore.cache([{ hash, mediaType, bytes }]).catch((error) => {
    if (!(error instanceof BlobStoreFault)) throw error;
  });
  return { bytes, mediaType };
}

/** 📤️ Writes a blob to the dev server's content-addressed store, which refuses bytes that do not match the address, and
 * caches it once the server has it. */
async function putCachedBlob(bytes: Uint8Array, mediaType: string): Promise<string> {
  const hash = blake3Hex(bytes);
  const response = await fetchWithTimeout(
    `${BLOB_ENDPOINT_PATH}?mediaType=${encodeURIComponent(mediaType)}&hash=${hash}`,
    { method: "PUT", headers: { "content-type": "application/octet-stream" }, body: new Uint8Array(bytes) },
    { timeoutMs: BLOB_FETCH_TIMEOUT_MS },
  );
  if (!response.ok) throw new Error(`blob put failed (${response.status})`);
  await blobStore.cache([{ hash, mediaType, bytes }]).catch((error) => {
    if (!(error instanceof BlobStoreFault)) throw error;
  });
  return hash;
}

// 🧷️ Referenced defensively so `getCachedBlob`/`putCachedBlob` aren't flagged unused before a
// plugin/UI surface calls into them — both are the intended entry points once one does.
void getCachedBlob;
void putCachedBlob;
