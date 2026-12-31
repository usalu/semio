/** 🫙️ The browser host of a guest's `blob-write` and `blob-load`: content blobs are pinned in the browser blob store under
 * their BLAKE3 address, and every request is completed exactly once. */
import { blake3Hex } from "@semio-tech/framework-hash";
import { encodeFaultPack } from "@semio-tech/framework/packs";
import { fetchWantedBlobBytes } from "../../../../../🏪️store/👷️worker/🫧️blob-transfer/🙋️want/🟦️.ts";
import { browserBlobStore, type BrowserBlobStore } from "../../../../../🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";

export const GUEST_BLOB_MAXIMUM_BYTES = 65536;
const GUEST_BLOB_MEDIA_TYPE = "application/octet-stream";

export type GuestBlobEffect = Readonly<{ tag: "blob-write" | "blob-load"; val: Readonly<{ req: bigint; params: Readonly<{ bytes?: unknown; hash?: unknown }> }> }>;
export type GuestBlobOutcome = Readonly<{ ok: Uint8Array }> | Readonly<{ fault: Uint8Array }>;
export type GuestBlobStore = Pick<BrowserBlobStore, "pin" | "get">;

export const isGuestBlobEffect = (effect: { readonly tag?: string }): boolean => effect.tag === "blob-write" || effect.tag === "blob-load";

let shared: GuestBlobStore | undefined;
export const guestBlobStore = (): GuestBlobStore => (shared ??= browserBlobStore({ factory: globalThis.indexedDB }));

function refusal(message: string): GuestBlobOutcome {
  const fault = { origin: "os", severity: "error", code: "os.blob-refused", message: message.slice(0, 256), retryable: false } as const;
  return { fault: encodeFaultPack(fault) };
}

/** 📬️ Settles one request. A write answers the address text once the blob is durably pinned for `holder`. */
export async function answerGuestBlob(store: GuestBlobStore, holder: string, effect: GuestBlobEffect, missing: typeof fetchWantedBlobBytes = fetchWantedBlobBytes): Promise<GuestBlobOutcome> {
  try {
    const { bytes, hash } = effect.val.params;
    if (effect.tag === "blob-load") {
      if (typeof hash !== "string" || !/^[0-9a-f]{64}$/.test(hash)) return refusal(`blob ${String(hash)} is nowhere`);
      const bytes = (await store.get(hash))?.bytes ?? (await missing(hash, async () => (await store.get(hash))?.bytes));
      if (!bytes) return refusal(`blob ${hash} is nowhere`);
      if (bytes.byteLength > GUEST_BLOB_MAXIMUM_BYTES || blake3Hex(bytes) !== hash) {
        return refusal(`blob ${hash} failed the guest blob extent or address check`);
      }
      return { ok: bytes };
    }
    if (!(bytes instanceof Uint8Array) && !Array.isArray(bytes)) return refusal("invalid guest blob bytes");
    if (bytes.length > GUEST_BLOB_MAXIMUM_BYTES) return refusal(`a guest blob holds at most ${GUEST_BLOB_MAXIMUM_BYTES} bytes`);
    if (Array.isArray(bytes)) {
      for (const byte of bytes) if (!Number.isInteger(byte) || byte < 0 || byte > 255) return refusal("invalid guest blob bytes");
    }
    const content = bytes instanceof Uint8Array ? bytes : Uint8Array.from(bytes);
    const address = blake3Hex(content);
    await store.pin(holder, [{ hash: address, mediaType: GUEST_BLOB_MEDIA_TYPE, bytes: content }]);
    return { ok: new TextEncoder().encode(address) };
  } catch (error) {
    return refusal(error instanceof Error ? error.message : String(error));
  }
}
