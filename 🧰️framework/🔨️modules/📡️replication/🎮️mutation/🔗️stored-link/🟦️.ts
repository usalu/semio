/** 🔗️ The blob trees behind the stored references of an operation, the TypeScript twin of `🦀️.rs`: an image is a tile tree, a
 * byte file a byte tree, and every transfer walks both the same way.
 * @see ./🦀️.rs */
import { blobLinks, imageLink, type TileLink } from "../../../🔲️pixels/🧱️tiles/🟦️.ts";
import { byteLink, byteLinks, parseStoredReferenceLine, type ByteTreeLink, type StoredReference } from "../🧱️byte-reference/🟦️.ts";

/** 🔗️ One named blob of an image or of a byte file, and what it has to be. */
export type StoredLink = TileLink | ByteTreeLink;

const isTile = (link: StoredLink): link is TileLink => "holds" in link;

/** 🌲️ The link to the root of the tree `reference` names; `null` for an inadmissible byte file. */
export const storedLink = (reference: StoredReference): StoredLink | null => ("byteSize" in reference ? byteLink(reference) : imageLink(reference));

/** 🍃️ Whether the blob names no other blob, so that a walk need not read it. */
export const isLeafLink = (link: StoredLink): boolean => (isTile(link) ? link.holds.kind === "tile" : link.kind === "chunk");

/** 🔑️ One key per blob and expectation. */
export const storedLinkKey = (link: StoredLink): string => `${link.hash}:${Object.values(isTile(link) ? link.holds : link).join(",")}`;

/** 🚶️ The blobs `bytes` name if they are the blob `link` asks for; `null` otherwise. */
export function storedChildren(link: StoredLink, bytes: Uint8Array): readonly StoredLink[] | null {
  if (!isTile(link)) return byteLinks(link, bytes);
  try {
    return blobLinks(link, bytes);
  } catch {
    return null;
  }
}

/** 👁️ The roots every canonical reference line names; `null` when one line is not canonical. */
export function referenceLineRoots(lines: Iterable<string | null | undefined>): StoredLink[] | null {
  const roots: StoredLink[] = [];
  for (const line of lines) {
    if (line === null || line === undefined) continue;
    const references = parseStoredReferenceLine(line);
    if (references === null) return null;
    for (const reference of references) roots.push(storedLink(reference)!);
  }
  return roots;
}
