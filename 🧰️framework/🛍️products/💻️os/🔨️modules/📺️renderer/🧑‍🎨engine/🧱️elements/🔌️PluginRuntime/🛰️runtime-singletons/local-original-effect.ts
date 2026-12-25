/** 📖️ The browser host of a guest's document original read for a document no hub serves: the originals come out of a
 * document original port, in the answer frames a hub answers with. */
import { originalClosedReceipt, originalFailureReceipt, originalMissingReceipt, originalOpenedReceipt, originalPageReceipt, originalReconciledReceipt } from "../../../../../🏪️store/👷️worker/🖼️canvas-original/🧾️receipt/🟦️.ts";
import type { CanvasOriginalPort, CanvasOriginalRequest } from "../../📐️Canvas2dHost/📦️original-port/🟦️.ts";
import { DOCUMENT_ORIGINAL_MISSING, localDocumentOriginals } from "../../🛠️ShellHelpers/🗄️document-originals/🟦️.ts";

const READS = ["document-original-open", "document-original-poll", "document-original-read", "document-original-close", "document-original-abandon"];

export type OriginalReadEffect = Readonly<{ tag: string; val: Readonly<{ req: bigint; link?: unknown; expectedHash?: unknown; owner?: unknown; offset?: unknown; length?: unknown; openReq?: unknown }> }>;

export const isOriginalReadEffect = (effect: { readonly tag?: string }): boolean => effect.tag !== undefined && READS.includes(effect.tag);

/** 🧵️ The reads one program holds open. */
export function createOriginalReadHost(port: () => CanvasOriginalPort = () => localDocumentOriginals().portFor(undefined)) {
  type Held = { openRequest: bigint; request: CanvasOriginalRequest };
  const held = new Map<bigint, Held>();
  const signal = new AbortController().signal;
  let owners = 0n;
  return async ({ tag, val }: OriginalReadEffect): Promise<Uint8Array> => {
    try {
      if (tag === "document-original-open") {
        const expected = Uint8Array.from(val.expectedHash as ArrayLike<number>);
        const hash = `blake3:${Array.from(expected, (byte) => byte.toString(16).padStart(2, "0")).join("")}`;
        const request = await port().open({ linkId: String(val.link), hash }, signal);
        const owner = ++owners;
        held.set(owner, { openRequest: val.req, request });
        return originalOpenedReceipt(owner, request.length, expected);
      }
      if (tag === "document-original-abandon") {
        const openRequest = BigInt(val.openReq as bigint | number);
        for (const [owner, read] of held) {
          if (read.openRequest !== openRequest) continue;
          read.request.cancel();
          held.delete(owner);
        }
        return originalReconciledReceipt(openRequest);
      }
      const owner = BigInt(val.owner as bigint | number);
      const read = held.get(owner);
      if (!read) return originalFailureReceipt(5);
      if (tag === "document-original-read") {
        const offset = Number(val.offset);
        return originalPageReceipt(owner, offset, await read.request.read(offset, Number(val.length), signal));
      }
      if (tag !== "document-original-close") return originalFailureReceipt(6);
      read.request.cancel();
      held.delete(owner);
      return originalClosedReceipt(owner);
    } catch (error) {
      return error instanceof Error && error.message === DOCUMENT_ORIGINAL_MISSING ? originalMissingReceipt(true) : originalFailureReceipt(2);
    }
  };
}
