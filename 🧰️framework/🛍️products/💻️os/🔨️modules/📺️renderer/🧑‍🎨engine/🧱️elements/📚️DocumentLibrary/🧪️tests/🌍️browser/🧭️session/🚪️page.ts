import { type ShellDocumentHostV1, documentsForShellV1 } from "../../../🪝️shell/🟦️.tsx";
import { programContentAbandonedV1 } from "../../../../🏛️ShellHost/🚪️program-retirement/🟦️.ts";
import { archiveByteFileStoreV1 } from "../../../../🏛️ShellHost/📤️document-transfer-tabs/🫧️byte-files/🟦️.ts";
import { createBrowserStoreV1 } from "../../../../../../../🏪️store/🌐️browser-store/🟦️.ts";
import { openIndexedRecordStoreV1 } from "../../../../../../../🏪️store/🌐️browser-store/🗄️indexed-db/🟦️.ts";
import { browserLibraryV1 } from "../../../../../../../🏪️store/🌐️browser-store/📚️library/🟦️.ts";
import { browserLibraryBlobsV1 } from "../../../🚪️opening/🟦️.ts";
import { byteFileUrl, writeByteFile } from "../../../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import corpus from "./🔣️.json" with { type: "json" };
const owner = documentsForShellV1({});

const calls: unknown[] = [];
const app = (role: "editor" | "viewer") => ({ id: `s.draw.drawing@1/*#${role}`, io: { artifactSchema: "s.draw.drawing", ports: [] }, commands: [{ args: [{ id: corpus.kept.declaringArgument, schema: { max: 750_000 } }] }] });
const apps = [app("editor"), app("viewer")];
let retainedDrawing = corpus.replacement.before;
let next = 0, delayed = false, finishLoad: (() => void) | undefined, aborted = false;
let pendingStart: Promise<unknown> | undefined;
let currentFiles: string[] | null = [];
let refusedAfterLoad = false, archiveRefused = false;
const handle = {
  createApp: async (id: string) => { calls.push(["create", id.split("#")[1]]); return ++next; },
  destroyApp: async (instance: number) => { calls.push(["destroy", instance]); },
  loadAppDocumentArchive: async (_instance: number, archive: { parent_pack: Uint8Array }, signal?: AbortSignal, progress?: (status: { completed: number; total: number }) => void) => {
    calls.push(["load", new TextDecoder().decode(archive.parent_pack)]);
    if (delayed) { signal?.addEventListener("abort", () => { aborted = true; }, { once: true }); progress?.({ completed: 2, total: 5 }); await new Promise<void>(resolve => { finishLoad = resolve; }); }
  },
  readAppDocumentArchive: async () => {
    if (archiveRefused) throw new Error("browser-fixture.archive-refused");
    return { parent_pack: new TextEncoder().encode(retainedDrawing), parent_spr: new Uint8Array(), members: [] };
  },
  readAppDocumentIdentity: async () => ({ parent_document_id: "program-document" }),
  readDecodedState: async (_instance: number, query: { part: string }) => {
    if (query.part !== "current-byte-references-v1" || currentFiles === null) throw new Error(corpus.kept.refusal);
    return { version: 1, generation: "1", incarnation: "1", revision: "0".repeat(64), references: currentFiles };
  },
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

async function replaceShown() {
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
  const replace = async () => {
    const outcome = await replaceBrowserDocumentV1(corpus.replacement.name, async () => {
      retainedDrawing = corpus.replacement.after;
      if (refusedAfterLoad) archiveRefused = true;
      bind();
      return "applied";
    }, result => result === "applied", { locale: "de-CH" });
    return { outcome, hostRenders, newKey: documentLibraryViewV1.snapshot().activeId !== visit.key };
  };
  return { replace, shown: () => documentLibraryViewV1.snapshot().activeId!, instance: next };
}

Object.assign(window, { harness: {
  start: () => start(owner),
  replaceAfterRender: async () => (await replaceShown()).replace(),
  replaceTwice: async () => {
    const file = new TextEncoder().encode(corpus.kept.file), store = await createBrowserStoreV1(await openIndexedRecordStoreV1());
    const reference = await writeByteFile(file.length, async (from, to) => file.subarray(from, to), async blobs => archiveByteFileStoreV1().pin("harness", blobs.map(blob => ({ ...blob, mediaType: "application/octet-stream" }))));
    const shown = await replaceShown();
    currentFiles = [byteFileUrl(reference)!.slice("semio-blob:".length)];
    await shown.replace();
    const first = await store.references(shown.shown());
    currentFiles = [];
    await shown.replace();
    return { first, second: await store.references(shown.shown()), written: reference.root };
  },
  saveReplaced: async () => {
    const file = new TextEncoder().encode(corpus.kept.file), blobs = archiveByteFileStoreV1();
    const reference = await writeByteFile(file.length, async (from, to) => file.subarray(from, to), async parts => blobs.pin("harness", parts.map(blob => ({ ...blob, mediaType: "application/octet-stream" }))));
    const shown = await replaceShown(), previous = shown.shown();
    currentFiles = [byteFileUrl(reference)!.slice("semio-blob:".length)];
    await shown.replace();
    const library = browserLibraryV1(await createBrowserStoreV1(await openIndexedRecordStoreV1()), browserLibraryBlobsV1(blobs));
    const saved = new TextDecoder().decode(await library.file(previous));
    return { named: saved.includes(reference.root), carried: saved.includes(corpus.kept.file) };
  },
  replaceUnkept: async () => {
    const shown = await replaceShown();
    const previous = shown.shown();
    refusedAfterLoad = true;
    const failed = await shown.replace().then(() => false, () => true);
    const retry = owner.documentLibraryViewV1.snapshot().retryStore;
    archiveRefused = false;
    retry?.();
    for (let attempt = 0; owner.documentLibraryViewV1.snapshot().retryStore && attempt < 100; attempt++) {
      await new Promise(resolve => setTimeout(resolve, 20));
    }
    const library = browserLibraryV1(await createBrowserStoreV1(await openIndexedRecordStoreV1()), browserLibraryBlobsV1(archiveByteFileStoreV1()));
    const recovered = shown.shown();
    const saved = new TextDecoder().decode(await library.file(recovered));
    return { failed, pendingRecovery: retry !== undefined, recovered: recovered !== previous && saved.includes(corpus.replacement.after), abandoned: programContentAbandonedV1(handle, shown.instance) };
  },
  beginDelayed: () => { delayed = true; pendingStart = start(owner); },
  recoverOwner: async () => {
    const visit = await start(owner);
    if (!("key" in visit)) throw new Error("Missing startup document");
    for (let attempt = 0; owner.documentLibraryViewV1.snapshot().activeId !== visit.key && attempt < 100; attempt++) await new Promise(resolve => setTimeout(resolve, 20));
    const previous = { handle: handle as never, instanceId: next, receipt: { runtimeKey: "r", clientInstanceId: "c" } };
    const binding = owner.browserDocumentWritersV1.binding(visit.key, previous);
    const tab = await owner.browserDocumentTabV1();
    const epoch = tab.epoch(visit.key);
    let instance = next + 1;
    const closed: unknown[] = [];
    const renderHost = () => owner.documentLibraryViewV1.bind({
      instance: () => instance,
      primaryApp: () => apps[0],
      programs: () => apps.map(app => ({ handle, app })),
      currentProgram: (program: unknown, chosen: unknown, id: number) => program === handle && chosen === apps[0] && id === instance,
      close: (receipt: unknown) => { closed.push(receipt); },
    } as unknown as ShellDocumentHostV1);
    renderHost();
    const selected = owner.browserRecoveryBindingV1(previous, [binding]) === binding;
    const staleReceipt = { runtimeKey: "r", clientInstanceId: "stale" };
    const staleRejected = !await owner.adoptRecoveredBrowserDocumentV1(previous, instance, binding, async () => { instance++; return staleReceipt; });
    instance--;
    const receipt = { runtimeKey: "r", clientInstanceId: "successor" };
    let replacement: typeof binding | undefined;
    const adopted = await owner.adoptRecoveredBrowserDocumentV1(previous, instance, binding, async fresh => { replacement = fresh; renderHost(); return receipt; });
    const successor = { handle: handle as never, instanceId: instance, receipt };
    await owner.releaseBrowserDocumentBindingV1(binding);
    const sibling = await start(documentsForShellV1({}));
    return {
      staleRejected, staleClosed: closed.length === 1 && closed[0] === staleReceipt, selected, adopted,
      sameDocument: owner.documentLibraryViewV1.snapshot().activeId === visit.key && (await handle.readAppDocumentIdentity()).parent_document_id === visit.documentId && "key" in sibling && sibling.key === visit.key && sibling.documentId === visit.documentId,
      exactBinding: replacement !== binding && owner.browserDocumentWritersV1.binding(visit.key, successor) === replacement,
      exactReceipt: replacement !== undefined && owner.browserRecoveryBindingV1(successor, [replacement]) === replacement,
      sameEpoch: epoch !== undefined && tab.epoch(visit.key) === epoch && replacement?.epoch === epoch,
      oldIgnored: owner.browserRecoveryBindingV1(previous, [binding]) === undefined,
      siblingRole: "role" in sibling ? sibling.role : null,
    };
  },
  finishDelayed: async () => { finishLoad?.(); return { result: await pendingStart, aborted, calls, view: owner.documentLibraryViewV1.snapshot() }; },
  sibling: async () => {
    const viewer = documentsForShellV1({});
    const opened = await start(viewer);
    if (!("role" in opened)) throw new Error("Missing sibling document");
    viewer.documentLibraryViewV1.show();
    return { role: opened.role, key: opened.key, ownerShown: owner.documentLibraryViewV1.snapshot().shown, viewerShown: viewer.documentLibraryViewV1.snapshot().shown };
  },
} });
