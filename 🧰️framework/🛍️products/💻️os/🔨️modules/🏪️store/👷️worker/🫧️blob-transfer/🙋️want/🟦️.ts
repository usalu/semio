/** 🙋️ How a page asks for a blob it lacks: the dev server's route first (folder documents), then the store worker's hub
 * documents over a channel. Only verified bytes are answered. */
import { blake3Hex } from "../../../../../../../🔨️modules/🔏️hash/🟦️.ts";

export const BLOB_WANT_CHANNEL = "semio-blob-want";
/** ⏳️ How long a hub document may take before the blob counts as not here. */
export const BLOB_WANT_TIMEOUT_MS = 8_000;
/** 📦️ The dev server's blob route (`BLOB_ENDPOINT_PATH`). */
const BLOB_ROUTE = "/semio-blob";

export type BlobWantMessage = Readonly<{ kind: "want" | "have"; hash: string }>;

async function fromRoute(hash: string): Promise<Uint8Array | undefined> {
  try {
    const response = await fetch(`${BLOB_ROUTE}/${hash}`, { signal: AbortSignal.timeout(BLOB_WANT_TIMEOUT_MS) });
    if (!response.ok) return undefined;
    const bytes = new Uint8Array(await response.arrayBuffer());
    return blake3Hex(bytes) === hash ? bytes : undefined;
  } catch {
    return undefined;
  }
}

function fromHub(hash: string, stored: () => Promise<Uint8Array | undefined>): Promise<Uint8Array | undefined> {
  if (typeof BroadcastChannel !== "function") return Promise.resolve(undefined);
  return new Promise((resolve) => {
    const channel = new BroadcastChannel(BLOB_WANT_CHANNEL);
    const settle = (): void => {
      clearTimeout(timer);
      channel.close();
      void stored().then(resolve, () => resolve(undefined));
    };
    const timer = setTimeout(settle, BLOB_WANT_TIMEOUT_MS);
    channel.onmessage = ({ data }: MessageEvent<BlobWantMessage>) => {
      if (data?.kind === "have" && data.hash === hash) settle();
    };
    channel.postMessage({ kind: "want", hash } satisfies BlobWantMessage);
  });
}

/** 🔎️ The bytes of `hash` from somewhere this page can reach; `stored` reads the browser blob store. */
export async function fetchWantedBlobBytes(hash: string, stored: () => Promise<Uint8Array | undefined>): Promise<Uint8Array | undefined> {
  return (await fromRoute(hash)) ?? (await fromHub(hash, stored));
}
