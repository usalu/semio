/** 🙋️ How a page asks for a blob it lacks: the dev server's route first (folder documents), then the store worker's hub
 * documents over a channel. Only verified bytes are answered. */
import { blake3Hex } from "../../../../../../../🔨️modules/🔏️hash/🟦️.ts";
import { BYTE_CHUNK_BYTES } from "../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import { readBoundedBlobBody } from "../../../📦️blob/http-body.ts";
import { staticSiteV1 } from "../../../../📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️static-site/🟦️.ts";

export const BLOB_WANT_CHANNEL = "semio-blob-want";
/** ⏳️ How long a hub document may take before the blob counts as not here. */
export const BLOB_WANT_TIMEOUT_MS = 8_000;
/** 📦️ The dev server's blob route (`BLOB_ENDPOINT_PATH`). */
const BLOB_ROUTE = "/semio-blob";

export type BlobWantMessage = Readonly<{ kind: "want" | "have"; hash: string }>;

async function fromRoute(hash: string, signal?: AbortSignal): Promise<Uint8Array | undefined> {
  signal?.throwIfAborted();
  const controller = new AbortController();
  const cancel = (): void => controller.abort(signal?.reason);
  const timer = setTimeout(() => controller.abort(), BLOB_WANT_TIMEOUT_MS);
  signal?.addEventListener("abort", cancel, { once: true });
  try {
    signal?.throwIfAborted();
    const response = await fetch(`${BLOB_ROUTE}/${hash}`, { signal: controller.signal });
    if (!response.ok) {
      void response.body?.cancel().catch(() => undefined);
      return undefined;
    }
    const bytes = await readBoundedBlobBody(response, BYTE_CHUNK_BYTES, controller.signal);
    signal?.throwIfAborted();
    return blake3Hex(bytes) === hash ? bytes : undefined;
  } catch {
    signal?.throwIfAborted();
    return undefined;
  } finally { clearTimeout(timer); signal?.removeEventListener("abort", cancel); }
}

function fromHub(hash: string, stored: () => Promise<Uint8Array | undefined>, signal?: AbortSignal): Promise<Uint8Array | undefined> {
  signal?.throwIfAborted();
  if (typeof BroadcastChannel !== "function") return Promise.resolve(undefined);
  return new Promise((resolve, reject) => {
    const channel = new BroadcastChannel(BLOB_WANT_CHANNEL);
    let waiting = true, settled = false;
    const close = (): void => {
      if (!waiting) return;
      waiting = false;
      clearTimeout(timer);
      channel.onmessage = null;
      channel.close();
    };
    const finish = (value: Uint8Array | undefined): void => { if (settled) return; settled = true; close(); signal?.removeEventListener("abort", cancel); resolve(value); };
    const cancel = (): void => { if (settled) return; settled = true; close(); signal?.removeEventListener("abort", cancel); reject(signal?.reason); };
    const settle = (): void => { if (!waiting || settled) return; close(); void Promise.resolve().then(stored).then(finish, () => finish(undefined)); };
    const timer = setTimeout(settle, BLOB_WANT_TIMEOUT_MS);
    signal?.addEventListener("abort", cancel, { once: true });
    if (signal?.aborted) { cancel(); return; }
    channel.onmessage = ({ data }: MessageEvent<BlobWantMessage>) => {
      if (data?.kind === "have" && data.hash === hash) settle();
    };
    channel.postMessage({ kind: "want", hash } satisfies BlobWantMessage);
  });
}

/** 🔎️ The bytes of `hash` from somewhere this page can reach; `stored` reads the browser blob store. */
export async function fetchWantedBlobBytes(hash: string, stored: () => Promise<Uint8Array | undefined>, signal?: AbortSignal): Promise<Uint8Array | undefined> {
  const route = await fromRoute(hash, signal);
  signal?.throwIfAborted();
  const bytes = route ?? (staticSiteV1() ? undefined : await fromHub(hash, stored, signal));
  return bytes && bytes.byteLength <= BYTE_CHUNK_BYTES ? bytes : undefined;
}
