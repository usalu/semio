import { expect, test } from "bun:test";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { ARCHIVE_SOURCE_V1, loadDocumentArchiveDecoderV1 } from "./bim-archive-source.mjs";

test("archive evidence loads its decoder from the selected absolute source root", async () => {
  const held = join(process.cwd(), "held-candidate"), live = join(process.cwd(), "live-candidate");
  const requested: string[] = [], decoder = () => "held";
  const load = async (url: string) => { requested.push(url); if (url !== pathToFileURL(join(held, ARCHIVE_SOURCE_V1)).href) throw Error("live source used"); return { decodeDocumentArchiveBytes: decoder }; };
  expect(await loadDocumentArchiveDecoderV1(held, load)).toBe(decoder);
  expect(requested).toEqual([pathToFileURL(join(held, ARCHIVE_SOURCE_V1)).href]);
  await expect(loadDocumentArchiveDecoderV1(live, load)).rejects.toThrow("live source used");
  await expect(loadDocumentArchiveDecoderV1("relative", load)).rejects.toThrow("absolute");
  await expect(loadDocumentArchiveDecoderV1(held, async () => ({}))).rejects.toThrow("decoder");
});
