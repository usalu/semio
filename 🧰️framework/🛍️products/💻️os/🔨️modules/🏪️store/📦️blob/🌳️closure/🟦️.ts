/** 🌳️ Walks the blobs a document's content references reach: each tree from its root, depth first, every address verified
 * against the bytes read. The tree format is injected, so archives, collection and transfer share one walk.
 * @see https://github.com/BLAKE3-team/BLAKE3-specs */
import { blake3Hex } from "@semio-tech/framework-hash";

export type ContentLink = Readonly<{ hash: string }>;
export type ContentTree<L extends ContentLink> = Readonly<{
  links(link: L, bytes: Uint8Array): readonly L[];
  leaf?(link: L): boolean;
}>;
export type ContentRead<L extends ContentLink> = (link: L, signal: AbortSignal) => Promise<Uint8Array | undefined>;
export type ContentProgress = Readonly<{ blobs: number; bytes: number }>;
export type ContentWalkOptions<L extends ContentLink> = Readonly<{
  signal?: AbortSignal;
  onBlob?(link: L, bytes: Uint8Array): Promise<void>;
  onProgress?(progress: ContentProgress): void;
}>;

export const CONTENT_FAULT_TEXTS = {
  "content.missing": {
    en: "A file this document uses is not here. Open the document where the file was added, or wait until it has arrived.",
    de: "Eine Datei, die dieses Dokument verwendet, ist nicht vorhanden. Das Dokument dort öffnen, wo die Datei hinzugefügt wurde, oder warten, bis sie angekommen ist.",
  },
  "content.corrupt": { en: "A file of this document is damaged and was refused.", de: "Eine Datei dieses Dokuments ist beschädigt und wurde abgelehnt." },
} as const;
export type ContentFaultCode = keyof typeof CONTENT_FAULT_TEXTS;

/** ⛔️ Why a closure could not be walked; `text` is the notice in every supported language. */
export class ContentClosureFault extends Error {
  readonly code: ContentFaultCode;
  readonly hash: string;
  readonly text: Readonly<{ en: string; de: string }>;
  constructor(code: ContentFaultCode, hash: string) {
    super(`${code} ${hash}`);
    this.name = "ContentClosureFault";
    this.code = code;
    this.hash = hash;
    this.text = CONTENT_FAULT_TEXTS[code];
  }
}

/** 🚶️ Answers every address reachable from `roots`, in the order first reached. A leaf of the tree is listed without being
 * read unless `onBlob` asks for its bytes. */
export async function walkContentClosure<L extends ContentLink>(roots: readonly L[], tree: ContentTree<L>, read: ContentRead<L>, options: ContentWalkOptions<L> = {}): Promise<ReadonlySet<string>> {
  const signal = options.signal ?? new AbortController().signal;
  const reached = new Set<string>(), expanded = new Set<string>(), pending = [...roots].reverse();
  let bytes = 0;
  while (pending.length) {
    signal.throwIfAborted();
    const link = pending.pop()!, key = JSON.stringify(link);
    if (expanded.has(key)) continue;
    expanded.add(key);
    if (!options.onBlob && tree.leaf?.(link)) {
      reached.add(link.hash);
      continue;
    }
    const blob = await read(link, signal);
    signal.throwIfAborted();
    if (!blob) throw new ContentClosureFault("content.missing", link.hash);
    if (blake3Hex(blob) !== link.hash) throw new ContentClosureFault("content.corrupt", link.hash);
    if (!reached.has(link.hash)) {
      reached.add(link.hash);
      bytes += blob.length;
      await options.onBlob?.(link, blob);
      options.onProgress?.({ blobs: reached.size, bytes });
    }
    const children = tree.links(link, blob);
    for (let at = children.length - 1; at >= 0; at--) pending.push(children[at]!);
  }
  return reached;
}
