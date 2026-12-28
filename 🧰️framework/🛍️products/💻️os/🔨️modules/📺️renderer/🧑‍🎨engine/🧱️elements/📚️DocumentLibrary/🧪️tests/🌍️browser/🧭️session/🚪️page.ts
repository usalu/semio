import { type ShellDocumentHostV1, documentsForShellV1 } from "../../../🪝️shell/🟦️.tsx";
import corpus from "./🔣️.json" with { type: "json" };
const owner = documentsForShellV1({});

const calls: unknown[] = [];
const app = (role: "editor" | "viewer") => ({ id: `s.draw.drawing@1/*#${role}`, io: { artifactSchema: "s.draw.drawing", ports: [] } });
const apps = [app("editor"), app("viewer")];
let retainedDrawing = corpus.replacement.before;
let next = 0, delayed = false, finishLoad: (() => void) | undefined, aborted = false;
let pendingStart: Promise<unknown> | undefined;
const handle = {
  createApp: async (id: string) => { calls.push(["create", id.split("#")[1]]); return ++next; },
  destroyApp: async (instance: number) => { calls.push(["destroy", instance]); },
  loadAppDocumentArchive: async (_instance: number, archive: { parent_pack: Uint8Array }, signal?: AbortSignal, progress?: (status: { completed: number; total: number }) => void) => {
    calls.push(["load", new TextDecoder().decode(archive.parent_pack)]);
    if (delayed) { signal?.addEventListener("abort", () => { aborted = true; }, { once: true }); progress?.({ completed: 2, total: 5 }); await new Promise<void>(resolve => { finishLoad = resolve; }); }
  },
  readAppDocumentArchive: async () => ({ parent_pack: new TextEncoder().encode(retainedDrawing), parent_spr: new Uint8Array(), members: [] }),
  readAppDocumentIdentity: async () => ({ parent_document_id: "program-document" }),
};

async function start({ documentLibraryViewV1, shellBrowserStartupV1 }: typeof owner) {
  const opened = await shellBrowserStartupV1(true, handle as never, apps[0] as never, apps as never, "de-CH");
  if (opened === null) return { opened: null, calls };
  const bound = new Promise<unknown>((resolve) => documentLibraryViewV1.bind({
    instance: () => opened.instanceId,
    currentProgram: (program: unknown, chosen: unknown, instanceId: number) => program === handle && chosen === opened.app && instanceId === opened.instanceId,
    programs: () => apps.map(app => ({ handle, app })),
    attach: async (...args: unknown[]) => { resolve([args[3], args[4]]); return { runtimeKey: "r", clientInstanceId: "c" }; },
  } as unknown as ShellDocumentHostV1));
  const [documentId, key] = await bound as [string, string];
  await new Promise((resolve) => setTimeout(resolve, 0));
  return { role: (opened.app.id as string).split("#")[1], documentId, key, calls, view: documentLibraryViewV1.snapshot() };
}

Object.assign(window, { harness: {
  start: () => start(owner),
  replaceAfterRender: async () => {
    const visit = await start(owner);
    if (!("key" in visit)) throw new Error("Missing startup document");
    const { documentLibraryViewV1, replaceBrowserDocumentV1 } = owner;
    for (let attempt = 0; documentLibraryViewV1.snapshot().activeId !== visit.key && attempt < 100; attempt++) {
      await new Promise(resolve => setTimeout(resolve, 20));
    }
    if (documentLibraryViewV1.snapshot().activeId !== visit.key) throw new Error("Startup attachment not ready");
    let hostRenders = 0;
    const bind = () => {
      hostRenders++;
      documentLibraryViewV1.bind({
        instance: () => next,
        primaryApp: () => apps[0],
        programs: () => apps.map(app => ({ handle, app })),
        currentProgram: (program: unknown, chosen: unknown, instanceId: number) => program === handle && chosen === apps[0] && instanceId === next,
        attach: async () => ({ runtimeKey: "r", clientInstanceId: String(hostRenders) }),
        close: () => {},
      } as unknown as ShellDocumentHostV1);
    };
    bind();
    const outcome = await replaceBrowserDocumentV1(corpus.replacement.name, async () => {
      retainedDrawing = corpus.replacement.after;
      bind();
      return "applied";
    }, result => result === "applied");
    return { outcome, hostRenders, newKey: documentLibraryViewV1.snapshot().activeId !== visit.key };
  },
  beginDelayed: () => { delayed = true; pendingStart = start(owner); },
  finishDelayed: async () => { finishLoad?.(); return { result: await pendingStart, aborted, calls, view: owner.documentLibraryViewV1.snapshot() }; },
  sibling: async () => {
    const viewer = documentsForShellV1({});
    const opened = await start(viewer);
    if (!("role" in opened)) throw new Error("Missing sibling document");
    viewer.documentLibraryViewV1.show();
    return { role: opened.role, key: opened.key, ownerShown: owner.documentLibraryViewV1.snapshot().shown, viewerShown: viewer.documentLibraryViewV1.snapshot().shown };
  },
} });
