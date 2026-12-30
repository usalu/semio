/** 🔗️ LAW: a new instance ends up holding the same document, and nothing but that document is ever written into its folder.
 * The folder is a real one; the program is the one part stood in for. Language-agnostic corpus `🔣️.json`.
 * @see ../🟦️.ts */
import { describe, expect, it } from "bun:test";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { Database } from "bun:sqlite";
import corpus from "./🔣️.json" with { type: "json" };
import { rebindDocumentV1, type DocumentRebindPortV1 } from "../🟦️.ts";
import { FolderArchivePersistenceV1, FolderReadBackRouteV1 } from "../../🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts";
import { readBackbonePayload, writeBackbonePayload } from "../../../../../../🧑‍💻dev/🔌️vite-plugins/🗄️backbone-storage/🟦️.ts";
import { decodeDocumentArchiveBytes, encodeDocumentArchiveBytes } from "../../../../../../../../../🔨️modules/🪢️wire-contracts/🟦️.ts";

type Holding = Readonly<{ documentId: string; content: string }>;
const text = new TextEncoder();
const encode = (holding: Holding): Uint8Array => encodeDocumentArchiveBytes({ parent_pack: [...text.encode(holding.documentId)], parent_spr: [...text.encode(holding.content)], members: [] });
const decode = (bytes: Uint8Array): Holding => {
  const archive = decodeDocumentArchiveBytes(bytes);
  return { documentId: new TextDecoder().decode(new Uint8Array(archive.parent_pack)), content: new TextDecoder().decode(new Uint8Array(archive.parent_spr)) };
};

describe("rebinding a document to a new instance", () => {
  it("releases the attachment if the reopened program cannot report its identity", async () => {
    const released: number[] = [];
    await expect(rebindDocumentV1({
      adopt: () => {},
      stored: async () => true,
      load: async () => false,
      open: async () => true,
      identity: async () => { throw new Error("identity unavailable"); },
      release: (_, id) => void released.push(id),
      wait: async () => {},
    }, { documentId: corpus.documentId }, 2)).rejects.toThrow("identity unavailable");
    expect(released).toEqual([2]);
  });

  for (const row of corpus.rows) {
    it(row.name, async () => {
      const folder = mkdtempSync(join(tmpdir(), "semio-rebind-"));
      const uri = `folder://${folder}`;
      try {
        if (row.stored !== null) await writeBackbonePayload(uri, corpus.documentId, "s.test", encode({ documentId: corpus.documentId, content: row.stored }));
        let program: Holding = corpus.blank;
        let adopted = false;
        let released = false;
        let attachedWithHeld: boolean | null = null;
        const port: DocumentRebindPortV1<{ documentId: string; archive?: Uint8Array }> = {
          adopt: () => (adopted = true),
          stored: async (document) => (await readBackbonePayload(uri, document.documentId)) !== null,
          load: async (_, __, archive) => ((program = decode(archive)), true),
          release: () => (released = true),
          open: async (document, _, holdsDocument) => {
            attachedWithHeld = holdsDocument;
            if (row.unloadable) return true;
            const write = async (): Promise<void> => writeBackbonePayload(uri, document.documentId, "s.test", encode(program));
            const route = new FolderReadBackRouteV1<Uint8Array>(new FolderArchivePersistenceV1(write), holdsDocument);
            const bytes = await readBackbonePayload(uri, document.documentId);
            if (bytes === null) await route.absent();
            else await route.archive(bytes, () => true, {
              merge: async (archive) => (decode(archive).documentId === program.documentId ? { kind: "merged", merged: 0, ahead: program.content === decode(archive).content ? 0 : 1 } : { kind: "unmergeable" }),
              load: async (archive) => ((program = decode(archive)), true),
              cancelled: () => false,
              detach: async () => {},
              history: async () => {},
              refresh: async () => {},
            });
            return true;
          },
          identity: async () => program.documentId,
          wait: async () => {},
        };
        const document = { documentId: corpus.documentId, ...(row.held === null ? {} : { archive: encode({ documentId: row.heldDocumentId ?? corpus.documentId, content: row.held }) }) };
        expect<string>(await rebindDocumentV1(port, document, 2)).toBe(row.outcome);
        if ("attachHeld" in row) {
          using oracle = new Database(":memory:");
          const expected = oracle.query("SELECT CASE WHEN ? IS NULL THEN NULL ELSE ? = ? END AS held")
            .get(row.stored, row.heldDocumentId!, corpus.documentId) as { held: number | null };
          expect(expected.held === null ? null : Boolean(expected.held)).toEqual(row.attachHeld);
          expect(attachedWithHeld).toEqual(row.attachHeld);
        }
        expect(adopted).toBe(true);
        expect(released).toBe(row.outcome === "other-document");
        expect<Holding>(program).toEqual(row.program);
        const written = await readBackbonePayload(uri, corpus.documentId);
        expect(written === null ? null : decode(written)).toEqual(row.folder === null ? null : { documentId: corpus.documentId, content: row.folder });
      } finally {
        rmSync(folder, { recursive: true, force: true });
      }
    });
  }
});
