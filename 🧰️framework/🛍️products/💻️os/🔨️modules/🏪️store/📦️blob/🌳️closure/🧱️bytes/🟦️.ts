/** 🧱️ The content tree of byte files: chunks are leaves, and every node has to fit the size its reference states. */
import { byteLinks, type ByteTreeLink } from "../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import { ContentClosureFault, type ContentTree } from "../🟦️.ts";

export const BYTE_CONTENT_TREE: ContentTree<ByteTreeLink> = {
  links(link, bytes) {
    const links = byteLinks(link, bytes);
    if (!links) throw new ContentClosureFault("content.corrupt", link.hash);
    return links;
  },
  leaf: link => link.kind === "chunk",
};
