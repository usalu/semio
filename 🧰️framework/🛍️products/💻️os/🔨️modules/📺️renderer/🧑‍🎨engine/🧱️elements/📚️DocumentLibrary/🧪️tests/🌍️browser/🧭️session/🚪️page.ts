import { type ShellDocumentHostV1, documentsForShellV1 } from "../../../🪝️shell/🟦️.tsx";
const owner = documentsForShellV1({});

const calls: unknown[] = [];
const app = (role: "editor" | "viewer") => ({ id: `s.draw.drawing@1/*#${role}`, io: { artifactSchema: "s.draw.drawing" } });
const apps = [app("editor"), app("viewer")];
let next = 0;
const handle = {
  createApp: async (id: string) => { calls.push(["create", id.split("#")[1]]); return ++next; },
  destroyApp: async () => {},
  loadAppDocumentArchive: async (_instance: number, archive: { parent_pack: Uint8Array }) => { calls.push(["load", new TextDecoder().decode(archive.parent_pack)]); },
  readAppDocumentArchive: async () => ({ parent_pack: new TextEncoder().encode("empty drawing"), parent_spr: new Uint8Array(), members: [] }),
  readAppDocumentIdentity: async () => ({ parent_document_id: "program-document" }),
};

async function start({ documentLibraryViewV1, shellBrowserStartupV1 }: typeof owner) {
  const opened = await shellBrowserStartupV1(true, handle as never, apps[0] as never, apps as never, "de-CH");
  if (opened === null) return { opened: null, calls };
  const bound = new Promise<unknown>((resolve) => documentLibraryViewV1.bind({ instance: () => opened.instanceId, attach: async (...args: unknown[]) => { resolve([args[3], args[4]]); return { runtimeKey: "r", clientInstanceId: "c" }; } } as unknown as ShellDocumentHostV1));
  const [documentId, key] = await bound as [string, string];
  await new Promise((resolve) => setTimeout(resolve, 0));
  return { role: (opened.app.id as string).split("#")[1], documentId, key, calls, view: documentLibraryViewV1.snapshot() };
}

Object.assign(window, { harness: {
  start: () => start(owner),
  sibling: async () => {
    const viewer = documentsForShellV1({});
    const opened = await start(viewer);
    if (!("role" in opened)) throw new Error("Missing sibling document");
    viewer.documentLibraryViewV1.show();
    return { role: opened.role, key: opened.key, ownerShown: owner.documentLibraryViewV1.snapshot().shown, viewerShown: viewer.documentLibraryViewV1.snapshot().shown };
  },
} });
