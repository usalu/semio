/** 🪢️ LAW: whatever step of keeping an autosaved document the program dies in, the restart finds exactly one of the old and
 * the new binding, with the complete content. The steps are the shell's own (`keepArtifactOpeningV1`, `autosaveReleaseV1`),
 * the folders real ones; the program is the one part stood in for. Language-agnostic corpus `🔀️swap.json`.
 * @see ../🟦️.ts */
import { describe, expect, it } from "bun:test";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import corpus from "./🔀️swap.json" with { type: "json" };
import { rebindDocumentV1 } from "../🟦️.ts";
import { autosaveReleaseV1, documentsOfInstanceV1, ReleasedDocumentsV1 } from "../../🗂️local-documents/🟦️.ts";
import { keepArtifactOpeningV1 } from "../../🗂️local-catalog/📥️artifact/💾️opening/🟦️.ts";
import { readBackbonePayload, writeBackbonePayload } from "../../../../../../🧑‍💻dev/🔌️vite-plugins/🗄️backbone-storage/🟦️.ts";
import { decodeDocumentArchiveBytes, encodeDocumentArchiveBytes } from "../../../../../../../../../🔨️modules/🪢️wire-contracts/🟦️.ts";

type Session = { readonly folder: string; readonly instanceId: number; heldArchive?: Uint8Array };
const text = new TextEncoder();
const pack = (content: string) => ({ parent_pack: [...text.encode(corpus.documentId)], parent_spr: [...text.encode(content)], members: [] });
const content = (bytes: Uint8Array): string => new TextDecoder().decode(new Uint8Array(decodeDocumentArchiveBytes(bytes).parent_spr));

describe("a program dying while its autosaved document is being kept", () => {
  for (const row of corpus.rows) {
    it(row.name, async () => {
      const dataDir = mkdtempSync(join(tmpdir(), "semio-swap-"));
      const autosaved = join(dataDir, "autosave");
      try {
        const documentId = corpus.documentId;
        const folder = (path: string): string => `folder://${path}`;
        await writeBackbonePayload(folder(autosaved), documentId, "s.test", encodeDocumentArchiveBytes(pack(row.autosaved)));
        const open = new Map<string, Session>([[documentId, { folder: autosaved, instanceId: 1, heldArchive: encodeDocumentArchiveBytes(pack(row.autosaved)) }]]);
        const released = new ReleasedDocumentsV1<Session>();
        const listed = new Set<string>();
        let reopened = 0;
        let keptFolder = "";
        let found: { folder: string; content: string } | null = null;
        const autosave = autosaveReleaseV1<Session>({
          open: () => open.get(documentId),
          key: () => documentId,
          hold: (session, archive) => (session.heldArchive = archive),
          released,
          close: async () => void open.delete(documentId),
          reopen: async (session) => (reopened++, open.set(documentId, session)),
        });
        const die = async (at: string): Promise<void> => {
          if (row.at !== at) return;
          const documents = documentsOfInstanceV1(open, released, (session) => session.instanceId === 1);
          expect(documents).toHaveLength(1);
          const [, session] = documents[0]!;
          let program = "";
          const outcome = await rebindDocumentV1(
            {
              adopt: () => {},
              stored: async () => (await readBackbonePayload(folder(session.folder), documentId)) !== null,
              load: async (_, __, archive) => ((program = content(archive)), true),
              open: async (_, __, holdsDocument) => {
                if (!holdsDocument) program = content((await readBackbonePayload(folder(session.folder), documentId))!);
                await writeBackbonePayload(folder(session.folder), documentId, "s.test", encodeDocumentArchiveBytes(pack(program)));
                return true;
              },
              identity: async () => documentId,
              release: () => {},
              wait: async () => {},
            },
            { documentId, archive: session.heldArchive },
            2,
          );
          expect(outcome).toBe("rebound");
          open.set(documentId, { ...session, instanceId: 2 });
          found = { folder: session.folder, content: program };
          throw new Error("program died");
        };
        const flow = keepArtifactOpeningV1({
          name: "Kept",
          schema: "s.test",
          surface: { pluginId: "s.test", appId: "editor" },
          dataDir,
          nowMs: 1,
          signal: new AbortController().signal,
          current: () => true,
          progress: () => {},
          identity: async () => ({ parent_document_id: documentId }),
          archive: async () => pack(corpus.complete),
          write: async (admission) => {
            keptFolder = admission.binding.path;
            await die("before-release");
            await autosave.release(admission.archive);
            await die("released");
            if (row.at === "write-refused") return false;
            await writeBackbonePayload(folder(keptFolder), documentId, "s.test", admission.archive);
            await die("written");
            return true;
          },
          attach: async () => {
            open.set(documentId, { folder: keptFolder, instanceId: 1 });
            await die("attached");
            return { runtimeKey: documentId, clientInstanceId: "kept" };
          },
          record: async () => (listed.add(documentId), await die("recorded"), true),
          publish: () => true,
          close: async () => {},
          unlist: async () => void listed.delete(documentId),
          report: () => {},
        }).then(
          () => autosave.commit(),
          async () => autosave.restore(),
        );
        await flow;
        const bound = open.get(documentId)!;
        expect(bound.folder === autosaved ? "autosaved" : "kept").toBe(row.bound);
        expect(open.size).toBe(1);
        expect(content((await readBackbonePayload(folder(bound.folder), documentId))!)).toBe(row.content);
        if (found !== null) expect((found as { content: string }).content).toBe(row.content);
        expect(reopened).toBe(row.reopened);
        expect(listed.has(documentId)).toBe(row.bound === "kept");
        expect(released.claim(() => true)).toEqual([]);
      } finally {
        rmSync(dataDir, { recursive: true, force: true });
      }
    });
  }
});
