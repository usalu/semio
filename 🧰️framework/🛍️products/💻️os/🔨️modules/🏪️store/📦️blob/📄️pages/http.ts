/** 🌐️ Bounded browser transport for immutable, content-addressed pages. */
import { blake3Hex } from "@semio-tech/framework-hash";
import { BLOB_ENDPOINT_PATH } from "@semio-tech/framework/backbone";
import { isBlobPageDigest, isBlobPageExtent, PAGED_BLOB_BYTES, PAGED_BLOB_MEDIA_TYPE, type PagedBlobStore } from "./🟦️.ts";

import { readBoundedBlobBody } from "../http-body.ts";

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
      const body = await readBoundedBlobBody(response, 128, signal);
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
      const page = await readBoundedBlobBody(response, PAGED_BLOB_BYTES, signal);
      if (!isBlobPageExtent(page.length) || blake3Hex(page) !== hash) throw new Error("Blob page download failed authentication");
      return page;
    },
  };
}
