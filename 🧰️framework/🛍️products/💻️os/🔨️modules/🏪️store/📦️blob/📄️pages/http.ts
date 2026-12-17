/** 🌐️ Bounded browser transport for immutable, content-addressed pages. */
import { blake3Hex } from "@semio-tech/framework-hash";
import { BLOB_ENDPOINT_PATH } from "@semio-tech/framework/backbone";
import { isBlobPageDigest, isBlobPageExtent, PAGED_BLOB_BYTES, PAGED_BLOB_MEDIA_TYPE, type PagedBlobStore } from "./🟦️.ts";

/** 👛️ Reads only the admitted response extent, including when a peer omits Content-Length. */
async function readBoundedBody(response: Response, maximum: number, signal: AbortSignal): Promise<Uint8Array> {
  const header = response.headers.get("content-length");
  const declared = header === null ? maximum : Number(header);
  if (!Number.isSafeInteger(declared) || declared < 0 || declared > maximum || !response.body) {
    await response.body?.cancel();
    throw new Error("Invalid blob page response extent");
  }
  const bytes = new Uint8Array(declared);
  const reader = response.body.getReader();
  let length = 0;
  try {
    while (true) {
      signal.throwIfAborted();
      const chunk = await reader.read();
      if (chunk.done) break;
      if (chunk.value.length > bytes.length - length) throw new Error("Blob page response exceeds its extent");
      bytes.set(chunk.value, length);
      length += chunk.value.length;
    }
  } catch (error) {
    await reader.cancel().catch(() => undefined);
    throw error;
  } finally {
    reader.releaseLock();
  }
  signal.throwIfAborted();
  if (header !== null && length !== declared) throw new Error("Blob page response ended early");
  return bytes.subarray(0, length);
}

/** 🔐 Reads and writes authenticated pages using the caller-provided origin and cancellation. */
export function browserBlobPageStore(origin: string, request: typeof fetch = fetch): PagedBlobStore {
  const endpoint = new URL(BLOB_ENDPOINT_PATH, origin);
  return {
    async put(hash, page, signal) {
      signal.throwIfAborted();
      if (!isBlobPageDigest(hash) || !isBlobPageExtent(page.length) || blake3Hex(page) !== hash) {
        throw new Error("Invalid blob page for upload");
      }
      const url = new URL(endpoint);
      url.searchParams.set("mediaType", PAGED_BLOB_MEDIA_TYPE);
      url.searchParams.set("hash", hash);
      const response = await request(url, { method: "PUT", signal, body: new Uint8Array(page), headers: { "content-type": PAGED_BLOB_MEDIA_TYPE } });
      if (!response.ok) {
        await response.body?.cancel();
        throw new Error(`Blob page upload failed (${response.status})`);
      }
      const body = await readBoundedBody(response, 128, signal);
      const receipt: { hash?: string } = JSON.parse(new TextDecoder().decode(body));
      if (receipt?.hash !== hash) throw new Error("Blob page upload returned a different digest");
    },
    async get(hash, signal) {
      signal.throwIfAborted();
      if (!isBlobPageDigest(hash)) throw new Error("Invalid blob page digest");
      const url = new URL(`${endpoint.pathname}/${hash}`, endpoint);
      url.searchParams.set("page", "1");
      const response = await request(url, { signal });
      if (response.status === 404) {
        await response.body?.cancel();
        return undefined;
      }
      if (!response.ok || response.headers.get("content-type") !== PAGED_BLOB_MEDIA_TYPE) {
        await response.body?.cancel();
        throw new Error(`Blob page download failed (${response.status})`);
      }
      const page = await readBoundedBody(response, PAGED_BLOB_BYTES, signal);
      if (!isBlobPageExtent(page.length) || blake3Hex(page) !== hash) throw new Error("Blob page download failed authentication");
      return page;
    },
  };
}
