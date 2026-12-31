import { isAbsolute, join } from "node:path";
import { pathToFileURL } from "node:url";

/** 📦️ The held source owner of the persisted document archive decoder. */
export const ARCHIVE_SOURCE_V1 = "🧰️framework/🔨️modules/🪢️wire-contracts/📦️archive/🟦️.ts";

/** 🔒️ Loads the decoder from the selected source cut rather than a workspace package link. */
export async function loadDocumentArchiveDecoderV1(root, load = url => import(url)) {
  if (!isAbsolute(root)) throw Error("An absolute archive source root is required");
  const module = await load(pathToFileURL(join(root, ARCHIVE_SOURCE_V1)).href);
  if (typeof module.decodeDocumentArchiveBytes !== "function") throw Error("The held archive decoder is unavailable");
  return module.decodeDocumentArchiveBytes;
}
