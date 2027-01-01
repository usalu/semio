/** 👯️ LAW: copies of one drawing carry one document id and stay drawings of their own: opening one from the list shows exactly that entry, never makes another, and leaves its twin as it was. */
import replaySwitch from "./replay-switch.json";
import displaced from "./displaced.json";
import { cleanup, fireEvent, render, renderHook, screen, waitFor } from "@testing-library/react";
import { createElement } from "react";
import { blake3 } from "@noble/hashes/blake3.js";
import { Blob as PlatformBlob } from "node:buffer";
import { archiveByteFileStoreV1 } from "../../../../🏛️ShellHost/📤️document-transfer-tabs/🫧️byte-files/🟦️.ts";
import { afterEach, describe, expect, it, vi } from "vitest";
import { decodeDocumentArchiveBytes, encodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import { withActiveBrowserCustodyV1 } from "../../../../../../../🏪️store/🌐️browser-store/🔒️custody/🧱️active/🟦️.ts";
import { browserLibraryV1 } from "../../../../../../../🏪️store/🌐️browser-store/📚️library/🟦️.ts";
import { createBrowserStoreV1, memoryRecordStoreV1 } from "../../../../../../../🏪️store/🌐️browser-store/🟦️.ts";
import { IndexedDbDouble } from "../../../../../../../🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";
import { abandonProgramContentV1, programContentAbandonedV1 } from "../../../../🏛️ShellHost/🚪️program-retirement/🟦️.ts";
import { withDocumentSwitchCancellationV1 } from "../../../../🏛️ShellHost/🔀️document-switch/🟦️.ts";
import { useShellActions } from "../../../../🏛️ShellHost/🖱️shell-actions/🟦️.ts";
import { createInputLedgerV1, createRefusalNoticeThrottleV1 } from "../../../../🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import { storageLimitV1 } from "../../../🧱️storage-limit/🟦️.ts";
import { StorageLimitNoticeV1 } from "../../../🧱️storage-limit/🟦️.tsx";
import { documentsForShellV1, type ShellDocumentHostV1 } from "../../../🪝️shell/🟦️.tsx";
import { createBrowserDocumentWritersV1 } from "../../../🗄️browser-documents/🎟️writers/🟦️.ts";

import normalOpenCancel from "./normal-open-cancel.json";
import { keptWindowConfigsV1 } from "../../../../💾️kept-view/🪟️window-configs/🟦️.ts";

const records = vi.hoisted(() => ({ current: undefined as unknown }));
vi.mock("../../../../../../../🏪️store/🌐️browser-store/🗄️indexed-db/🟦️.ts", () => ({ openIndexedRecordStoreV1: async () => records.current }));

type Drawing = Readonly<{ id: string; name: string; count: number }>;
const archiveOf = (drawing: Drawing) => ({ parent_pack: Array.from(new TextEncoder().encode(JSON.stringify(drawing))), parent_spr: Array.from(new TextEncoder().encode(drawing.name)), members: [] });
const drawingOf = (archive: { parent_pack: ArrayLike<number> }): Drawing => JSON.parse(new TextDecoder().decode(Uint8Array.from(archive.parent_pack)));
const stored = (bytes: Uint8Array): Drawing => drawingOf(decodeDocumentArchiveBytes(bytes));

afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.unstubAllGlobals(); localStorage.clear(); document.documentElement.lang = ""; });
let fixtureRuns = 0;

async function page(withImage = false, missingImage = false) {
  vi.stubGlobal("Blob", PlatformBlob);
  vi.stubGlobal("indexedDB", new IndexedDbDouble().factory);
  const heldLocks=new Map<string,{revoke(error:Error):void}>();
  const locks={request:async(name:string,_options:unknown,run:(lock:unknown)=>Promise<unknown>)=>{if(heldLocks.has(name))return run(null);const cancelled=Promise.withResolvers<never>(),held={revoke:cancelled.reject};heldLocks.set(name,held);try{return await Promise.race([run({name,mode:"exclusive"}),cancelled.promise]);}finally{if(heldLocks.get(name)===held)heldLocks.delete(name);}},query:async()=>({held:[...heldLocks.keys()].map(name=>({name,clientId:"fixture"}))})};
  vi.stubGlobal("navigator",{...globalThis.navigator,locks});
  const memory = memoryRecordStoreV1();
  records.current = memory;
  const store = await createBrowserStoreV1(memory), library = browserLibraryV1(store, { get: async () => undefined, pin: async () => {}, hold: async () => [], acknowledge: async () => ({released:0,retained:0}) }, undefined, locks as never);
  const transferControl = new AbortController();
  const programs = new Map<number, Drawing>();
  const sessions = new Map<string, Readonly<{ instanceId: number; clientInstanceId: string; binding: never }>>();
  let instances = 0, shownInstance = 0, clients = 0;
  const faults = { load: 0, attach: 0, close: 0, quiesce: 0 };
  const failing = (step: keyof typeof faults): boolean => (faults[step] > 0 ? (faults[step]--, true) : false);
  const bytes = Uint8Array.from(Buffer.from(displaced.pngBase64, "base64")); if (missingImage) bytes[bytes.length - 1] ^= 1;
  const hash = Buffer.from(blake3(bytes)).toString("hex"), notices: string[] = [];
  if (withImage && !missingImage) await archiveByteFileStoreV1().pin("fixture", [{hash,mediaType:"image/png",encoding:"raw",bytes}]);
  const handle = {
    pluginId: `s.law.${++fixtureRuns}`,
    createApp: async () => { const id = ++instances; programs.set(id, { id: `born-${id}`, name: "", count: 0 }); return id; },
    destroyApp: async (id: number) => { programs.delete(id); },
    loadAppDocumentArchive: async (id: number, archive: ReturnType<typeof decodeDocumentArchiveBytes>) => { if (failing("load")) throw new Error("law.load"); programs.set(id, drawingOf(archive)); },
    readAppDocumentArchive: async (id: number) => archiveOf(programs.get(id)!),
    readAppDocumentIdentity: async (id: number) => ({ parent_document_id: programs.get(id)!.id }),
    readHistory: async () => ({ editCount: 1, upserts: [] }),
    readDecodedState: async () => ({ version: 1, generation: "1", incarnation: "1", revision: "0".repeat(64), references: withImage ? [hash + `:${bytes.length}b`] : [] }),
  };
  const app = { id: "s.law.drawing@1/core#editor", role: "editor", io: { artifactSchema: "law.drawing", ports: [] }, commands: withImage ? [{args:[{id:"fileReferenceAbove",schema:{kind:"number",max:750000}}]}] : [] };
  const shell = documentsForShellV1({});
  const host = {
    programs: () => [{ handle, app }],
    primaryApp: () => app,
    instance: () => shownInstance,
    activeKey: () => null,
    quiesce: async () => !failing("quiesce"),
    attach: async (_handle: unknown, _app: unknown, instanceId: number, documentId: string, _key: string, binding: never) => {
      if (failing("attach")) return null;
      const clientInstanceId = `client-${++clients}`;
      sessions.set(documentId, { instanceId, clientInstanceId, binding });
      return { runtimeKey: documentId, clientInstanceId };
    },
    close: (receipt: { runtimeKey: string; clientInstanceId: string }) => {
      const held = sessions.get(receipt.runtimeKey);
      if (held?.clientInstanceId !== receipt.clientInstanceId) return;
      if (failing("close")) throw new Error("law.close");
      sessions.delete(receipt.runtimeKey);
      void shell.releaseBrowserDocumentBindingV1(held.binding);
    },
    currentProgram: () => true,
    destroy: async (_handle: unknown, instanceId: number) => { programs.delete(instanceId); },
    publish: async (_handle: unknown, _app: unknown, instanceId: number) => {
      const previous = shownInstance;
      shownInstance = instanceId;
      if (previous === 0 || previous === instanceId || programContentAbandonedV1(handle, previous) || [...sessions.values()].some((session) => session.instanceId === previous)) return true;
      await shell.keepImportedProgramV1(handle as never, app as never, previous, "", new AbortController().signal, undefined, async () => true);
      shownInstance = instanceId;
      return true;
    },
    transfer: async (_name: string, signal: AbortSignal, run: (task: { signal: AbortSignal; progress(): void }) => Promise<void>) => run({ signal: AbortSignal.any([signal, transferControl.signal]), progress: () => {} }),
    importArchive: async () => false,
    notify: (message: string) => { notices.push(message); },
  } as unknown as ShellDocumentHostV1;
  const first = await library.create("Alpha", "law.drawing");
  await withActiveBrowserCustodyV1(store,locks as never,first,scope=>store.write(first, encodeDocumentArchiveBytes(archiveOf({ id: "doc-1", name: "Alpha", count: 12 }) as never), null, { schema: "law.drawing", custody:scope.custody }));
  shell.documentLibraryViewV1.bind(host);
  const started = await shell.shellBrowserStartupV1(true, handle as never, app as never, [app as never], "en");
  shownInstance = started!.instanceId;
  shell.documentLibraryViewV1.bind(host);
  await waitFor(() => expect(shell.documentLibraryViewV1.snapshot().activeId).toBe(first));
  const edit = async (change: Partial<Drawing>) => {
    const next = { ...programs.get(shownInstance)!, ...change };
    programs.set(shownInstance, next);
    const key = shell.documentLibraryViewV1.snapshot().activeId!;
    await withActiveBrowserCustodyV1(store,locks as never,key,async scope=>store.write(key, encodeDocumentArchiveBytes(archiveOf(next) as never), (await store.read(key))!.revision,{custody:scope.custody}));
  };
  const editLocal = (change: Partial<Drawing>) => { programs.set(shownInstance, { ...programs.get(shownInstance)!, ...change }); };
  const open = async (key: string, name: string) => {
    shell.documentLibraryViewV1.show();
    cleanup();
    render(createElement(shell.ShellDocumentLibraryV1, { locale: "en" }));
    fireEvent.click(await screen.findByRole("button", { name: `Open “${name}”` }));
    await waitFor(() => expect(shell.documentLibraryViewV1.snapshot().activeId).toBe(key), { timeout: 4_000 });
  };
  const listed = async () => (await library.list()).length;
  const press = async (name: string) => {
    shell.documentLibraryViewV1.show();
    cleanup();
    render(createElement(shell.ShellDocumentLibraryV1, { locale: "en" }));
    fireEvent.click(await screen.findByRole("button", { name: `Open “${name}”` }));
  };
  const attached = () => [...sessions.values()].filter((session) => session.instanceId === shownInstance).map((session) => (session.binding as { key: string }).key);
  const markLimit = () => storageLimitV1.storable(handle, shownInstance, encodeDocumentArchiveBytes(archiveOf(programs.get(shownInstance)!) as never));
  const replaceExample = (locale: string) => shell.replaceBrowserDocumentV1("Example", async () => { programs.set(shownInstance, { id: "example", name: "Example", count: 1 }); return "applied"; }, result => result === "applied", { locale });
  return { first, library, handle, programs, transferControl, edit, editLocal, markLimit, replaceExample, open, listed, press, attached, faults, shell, notices, hash, lose: () => heldLocks.get(`semio-local-documents:${first}`)?.revoke(new Error("lock stolen")), claim: () => store.claim(first), references: (key: string) => store.references(key), image: () => archiveByteFileStoreV1().get(hash), screen: () => programs.get(shownInstance)!, saved: async (key: string) => stored((await store.read(key))!.bytes) };
}

describe("a forcibly displaced editor", () => {
  it("opens the displaced save picker in the original click before encoding the archive", async () => {
    const at = await page(true);
    renderHook(() => at.shell.useHeldUpdateV1(true));
    at.editLocal({ name: "Unsaved", count: 99 });
    at.lose();
    await waitFor(() => expect(at.shell.documentLibraryViewV1.snapshot().handover).toBe("lost"));
    await at.claim();
    const write = vi.fn(async (_blob: Blob) => {});
    const close = vi.fn(async () => {});
    const picker = vi.fn(async () => ({ createWritable: async () => ({ write, close }) }));
    vi.stubGlobal("showSaveFilePicker", picker);
    const read = vi.spyOn(at.handle, "readAppDocumentArchive");
    render(createElement(at.shell.ShellDocumentSaveStateV1, { locale: "en" }));
    const button = await screen.findByRole("button", { name: "Save as file" });
    fireEvent.click(button);
    expect.soft(picker).toHaveBeenCalledOnce();
    expect.soft(picker).toHaveBeenCalledWith(expect.objectContaining({ suggestedName: expect.stringMatching(/^Recovered drawing \d{4}-\d{2}-\d{2}\.semio-document$/u) }));
    expect.soft(read).not.toHaveBeenCalled();
    await waitFor(() => expect(close).toHaveBeenCalledOnce());
    expect(new TextDecoder().decode(await write.mock.calls[0]![0].arrayBuffer())).toContain("Unsaved");
    expect((await at.saved(at.first)).count).toBe(12);
  });

  it("keeps one recovery action in flight and restores both controls after cancelling", async () => {
    const at = await page(true);
    renderHook(() => at.shell.useHeldUpdateV1(true));
    at.editLocal({ name: "Unsaved", count: 99 });
    at.lose();
    await waitFor(() => expect(at.shell.documentLibraryViewV1.snapshot().handover).toBe("lost"));
    await at.claim();
    const destination = Promise.withResolvers<never>();
    const picker = vi.fn(() => destination.promise);
    vi.stubGlobal("showSaveFilePicker", picker);
    const read = vi.spyOn(at.handle, "readAppDocumentArchive");
    render(createElement(at.shell.ShellDocumentSaveStateV1, { locale: "en" }));
    const save = await screen.findByRole("button", { name: "Save as file" });
    const copy = screen.getByRole("button", { name: "Open as a copy" });
    fireEvent.click(save);
    try {
      expect.soft((save as HTMLButtonElement).disabled).toBe(false);
      expect.soft(save.getAttribute("aria-disabled")).toBe("true");
      expect.soft((copy as HTMLButtonElement).disabled).toBe(true);
      fireEvent.click(save);
      expect.soft(picker).toHaveBeenCalledOnce();
    } finally { destination.reject(new DOMException("cancelled", "AbortError")); }
    await waitFor(() => expect(save.hasAttribute("aria-disabled")).toBe(false));
    expect((copy as HTMLButtonElement).disabled).toBe(false);
    expect(read).not.toHaveBeenCalled();
    expect(at.screen().count).toBe(99);
    expect((await at.saved(at.first)).count).toBe(12);
    expect(at.notices).toEqual([]);
  });

  it("saves the displaced unsaved archive and image without writing the original", async () => {
    const at = await page(true); const captured: Blob[] = [];
    const OriginalURL = URL; vi.stubGlobal("URL", class extends OriginalURL { static createObjectURL(blob: Blob) { captured.push(blob); return "blob:fixture"; } static revokeObjectURL() {} });
    const click = vi.spyOn(HTMLAnchorElement.prototype, "click").mockImplementation(() => {});
    try {
      renderHook(() => at.shell.useHeldUpdateV1(true)); at.editLocal({ name: "Unsaved", count: 99 }); at.lose();
      await waitFor(() => expect(at.shell.documentLibraryViewV1.snapshot().handover).toBe("lost")); await at.claim();
      render(createElement(at.shell.ShellDocumentSaveStateV1, { locale: "en" }));
      fireEvent.click(await screen.findByRole("button", { name: "Save as file" }));
      await waitFor(() => expect(captured).toHaveLength(1));
      const file = new Uint8Array(await captured[0]!.arrayBuffer());
      const text = new TextDecoder().decode(file); expect(text).toContain("Unsaved"); const image = Uint8Array.from(Buffer.from(displaced.pngBase64, "base64")); expect(file.slice(-image.length)).toEqual(image);
      expect((await at.saved(at.first)).count).toBe(12); expect(await at.listed()).toBe(1); expect(click).toHaveBeenCalledOnce();
    } finally { click.mockRestore(); }
  });

  it("reports a missing image and leaves the unsaved drawing available", async () => {
    const at = await page(true, true), logged = vi.spyOn(console, "error").mockImplementation(() => {});
    try {
      renderHook(() => at.shell.useHeldUpdateV1(true)); at.editLocal({ name: "Unsaved", count: 99 }); at.lose();
      await waitFor(() => expect(at.shell.documentLibraryViewV1.snapshot().handover).toBe("lost")); await at.claim();
      render(createElement(at.shell.ShellDocumentSaveStateV1, { locale: "en" }));
      fireEvent.click(await screen.findByRole("button", { name: "Open as a copy" }));
      await waitFor(() => expect(at.notices).toContain("The copy could not be opened. Your unsaved drawing remains here."));
      expect(await at.listed()).toBe(1); expect(at.screen().count).toBe(99); expect((await at.saved(at.first)).count).toBe(12);
    } finally { logged.mockRestore(); }
  });

  it("opens its unsaved drawing and image as a separate copy", async () => {
    const at = await page(true);
    renderHook(() => at.shell.useHeldUpdateV1(true));
    at.editLocal({ name: "Unsaved", count: 99 });
    at.lose();
    await waitFor(() => expect(at.shell.documentLibraryViewV1.snapshot().handover).toBe("lost"));
    expect((await at.shell.browserDocumentTabV1()).epoch(at.first)).toBeUndefined();
    await at.claim();
    render(createElement(at.shell.ShellDocumentSaveStateV1, { locale: "en" }));
    fireEvent.click(await screen.findByRole("button", { name: "Open as a copy" }));
    await waitFor(async () => expect(await at.listed()).toBe(2), { timeout: 4_000 });
    const copy = (await at.library.list()).find(row => row.id !== at.first)!;
    await waitFor(() => expect(at.screen()).toEqual({ id: "doc-1", name: "Unsaved", count: 99 }), { timeout: 4_000 });
    expect(await at.saved(at.first)).toEqual({ id: "doc-1", name: "Alpha", count: 12 });
    expect(await at.saved(copy.id)).toEqual({ id: "doc-1", name: "Unsaved", count: 99 });
    expect(await at.references(copy.id)).toContain(at.hash);
    expect((await at.image())?.bytes).toEqual(Uint8Array.from(Buffer.from(displaced.pngBase64, "base64")));
  });
});

describe("two entries that carry one document id", () => {
  it("opens the original after its copy was edited, and the copy after the original was edited, each unchanged and no entry more", async () => {
    const at = await page();
    const copy = await at.library.duplicate(at.first, "Alpha copy");
    await at.open(copy, "Alpha copy");
    expect(at.screen()).toEqual({ id: "doc-1", name: "Alpha", count: 12 });
    await at.edit({ name: "Copy edited", count: 13 });
    await at.open(at.first, "Alpha");
    expect(at.screen()).toEqual({ id: "doc-1", name: "Alpha", count: 12 });
    expect(await at.listed()).toBe(2);
    await at.edit({ count: 14 });
    await at.open(copy, "Alpha copy");
    expect(at.screen()).toEqual({ id: "doc-1", name: "Copy edited", count: 13 });
    expect(await at.saved(at.first)).toEqual({ id: "doc-1", name: "Alpha", count: 14 });
    expect(await at.saved(copy)).toEqual({ id: "doc-1", name: "Copy edited", count: 13 });
    expect(await at.listed()).toBe(2);
  });
});

describe("cancelled normal twin opening", () => {
  it.each(normalOpenCancel.cases)("does not continue the $phase after cancellation", async ({ phase, restoreCalls }) => {
    vi.spyOn(console, "error").mockImplementation(() => {});
    vi.spyOn(console, "warn").mockImplementation(() => {});
    const at = await page();
    const copy = await at.library.duplicate(at.first, "Alpha copy");
    const entered = Promise.withResolvers<void>(), release = Promise.withResolvers<void>();
    const read = at.handle.readAppDocumentIdentity;
    vi.spyOn(at.handle, "readAppDocumentIdentity").mockImplementation(async id => {
      if ((phase === "incoming identity" && id !== 1) || (phase === "shown identity" && id === 1)) { entered.resolve(); await release.promise; }
      return read(id);
    });
    const restore = vi.spyOn(keptWindowConfigsV1, "restore");
    await at.press("Alpha copy");
    await entered.promise;
    at.transferControl.abort();
    release.resolve();
    await waitFor(() => expect(at.programs.size).toBe(1));
    expect(at.attached().includes(at.first)).toBe(normalOpenCancel.originalAttached);
    expect(programContentAbandonedV1(at.handle, 1)).toBe(normalOpenCancel.originalAbandoned);
    expect(at.shell.documentLibraryViewV1.snapshot().activeId).toBe(at.first);
    expect(restore).toHaveBeenCalledTimes(restoreCalls);
    expect(restore.mock.calls.every(([, instance]) => instance !== 1)).toBe(true);
    expect((await at.saved(copy)).count).toBe(12);
  });
});

describe("an opening that fails", () => {
  it.each([
    ["load", 1],
    ["attach", 1],
    ["close", 1],
    ["attach", 2],
  ] as const)("leaves the shown entry attached and no entry more when the %s step fails %i time(s)", async (step, times) => {
    vi.spyOn(console, "error").mockImplementation(() => {});
    vi.spyOn(console, "warn").mockImplementation(() => {});
    const at = await page();
    const copy = await at.library.duplicate(at.first, "Alpha copy");
    await at.edit({ count: 14 });
    at.faults[step] = times;
    await at.press("Alpha copy");
    await waitFor(() => expect(at.faults[step]).toBe(0), { timeout: 4_000 });
    await waitFor(() => expect(at.attached()).toEqual([at.first]), { timeout: 4_000 });
    expect(at.screen()).toEqual({ id: "doc-1", name: "Alpha", count: 14 });
    expect(at.shell.documentLibraryViewV1.snapshot().activeId).toBe(at.first);
    await at.edit({ count: 15 });
    expect(await at.saved(at.first)).toEqual({ id: "doc-1", name: "Alpha", count: 15 });
    expect(await at.saved(copy)).toEqual({ id: "doc-1", name: "Alpha", count: 12 });
    expect(await at.listed()).toBe(2);
  });

  it("says that the drawing is not saved while no way works, and saves it once one does", async () => {
    vi.spyOn(console, "error").mockImplementation(() => {});
    vi.spyOn(console, "warn").mockImplementation(() => {});
    const at = await page();
    await at.library.duplicate(at.first, "Alpha copy");
    at.faults.attach = 1_000;
    await at.press("Alpha copy");
    await waitFor(() => expect(at.shell.documentLibraryViewV1.snapshot().retryStore).toBeDefined(), { timeout: 4_000 });
    expect(at.attached()).toEqual([]);
    at.faults.attach = 0;
    at.shell.documentLibraryViewV1.snapshot().retryStore!();
    await waitFor(() => expect(at.attached()).toEqual([at.first]), { timeout: 4_000 });
    await waitFor(() => expect(at.shell.documentLibraryViewV1.snapshot().retryStore).toBeUndefined());
    expect(await at.listed()).toBe(2);
  });
});

describe("a write from a session opened for another entry", () => {
  it("is refused and said: by the program's binding, and by the store's claim", async () => {
    const store = await createBrowserStoreV1(memoryRecordStoreV1());
    const locks={request:async(name:string,_options:unknown,run:(lock:unknown)=>Promise<unknown>)=>run({name,mode:"exclusive"})} as unknown as Pick<LockManager,"request">;
    const ids=["original","copy"], library=browserLibraryV1(store,{get:async()=>undefined,pin:async()=>{},hold:async()=>[],acknowledge:async()=>({released:0,retained:0})},()=>ids.shift()!,locks);
    await library.create("Original","drawing");await library.create("Copy","drawing");
    let refused = 0;
    const writers = createBrowserDocumentWritersV1(async () => ({ claim: async (id: string) => ({ role: "editor" as const, epoch: await store.claim(id) }), epoch: () => undefined, release: () => {} }) as never, () => { refused++; });
    const program = { handle: {}, instanceId: 1 }, signal = new AbortController().signal;
    expect(await writers.open("original", program, signal, async () => "bound")).toBe("bound");
    const held = new Map([["original", await store.claim("original")], ["copy", await store.claim("copy")]]);
    expect(held.get("original")).not.toBe(held.get("copy"));
    await withActiveBrowserCustodyV1(store,locks,"copy",async scope=>{
      expect(await store.write("copy",new Uint8Array([1]),null,{epoch:held.get("original")!,custody:scope.custody})).toEqual({ok:false,reason:"follower"});
      expect(await store.read("copy")).toBeNull();
      expect(await store.write("copy",new Uint8Array([2]),null,{epoch:held.get("copy")!,custody:scope.custody})).toEqual({ok:true,revision:1});
    });
    expect(Array.from((await store.read("copy"))!.bytes)).toEqual([2]);
    const fresh = createBrowserDocumentWritersV1(async () => ({ claim: async () => ({ role: "editor" as const, epoch: 7 }), epoch: () => 7, release: () => {} }) as never, () => { refused++; });
    await fresh.open("original", program, signal, async () => "bound");
    await expect(fresh.open("copy", program, signal, async () => "bound")).rejects.toThrow("browser-document.other-entry");
    expect(refused).toBe(1);
  });
});

describe("opening a twin after the replay limit", () => {
  it.each([
    ["en", "Drop everything since the saved version? This cannot be undone."],
    ["de", "Alles seit der gespeicherten Version verwerfen? Das lässt sich nicht rückgängig machen."],
  ])("asks in %s and leaves the unsaved work intact when cancelled",async(locale,wording)=>{
    document.documentElement.lang=locale;
    vi.spyOn(console,"error").mockImplementation(()=>{});vi.spyOn(console,"warn").mockImplementation(()=>{});
    const confirm=vi.spyOn(window,"confirm").mockReturnValue(false),at=await page();
    await at.library.duplicate(at.first,replaySwitch.target);
    at.editLocal(replaySwitch.unsaved);
    expect(await at.saved(at.first)).toEqual(replaySwitch.durable);
    expect(at.screen()).toEqual(replaySwitch.unsaved);
    expect(at.markLimit()).toBe(false);
    const notice=render(createElement(StorageLimitNoticeV1,{locale,children:createElement("span",null,"saved")}));
    fireEvent.click(screen.getByRole("button",{name:locale==="de"?"Ohne Speichern weiterarbeiten":"Go on without saving"}));
    notice.unmount();
    await at.press(replaySwitch.target);
    await waitFor(()=>expect(confirm).toHaveBeenCalledWith(wording),{timeout:4_000});
    expect(at.screen()).toEqual(replaySwitch.unsaved);
    expect(at.attached()).toEqual([at.first]);
    expect(await at.saved(at.first)).toEqual(replaySwitch.durable);
  });
  it("opens the twin after explicit discard and keeps the previous durable version",async()=>{
    vi.spyOn(console,"error").mockImplementation(()=>{});vi.spyOn(console,"warn").mockImplementation(()=>{});
    const confirm=vi.spyOn(window,"confirm").mockReturnValue(true),at=await page();
    const copy=await at.library.duplicate(at.first,replaySwitch.target);
    at.editLocal(replaySwitch.unsaved);
    await at.open(copy,replaySwitch.target);
    expect(confirm).toHaveBeenCalledOnce();
    expect(at.screen()).toEqual(replaySwitch.durable);
    expect(await at.saved(at.first)).toEqual(replaySwitch.durable);
  });
  it("opens a saved twin without a discard confirmation",async()=>{
    const confirm=vi.spyOn(window,"confirm").mockReturnValue(false),at=await page();
    const copy=await at.library.duplicate(at.first,replaySwitch.target);
    await at.edit({count:13});
    await at.open(copy,replaySwitch.target);
    expect(confirm).not.toHaveBeenCalled();
    expect((await at.saved(at.first)).count).toBe(13);
  });
});

describe("selecting an example after the replay limit",()=>{
 it.each([
  ["en","Drop everything since the saved version? This cannot be undone."],
  ["de","Alles seit der gespeicherten Version verwerfen? Das lässt sich nicht rückgängig machen."],
 ])("treats a refused %s discard as a cancelled action",async(locale,wording)=>{
  vi.spyOn(console,"error").mockImplementation(()=>{});vi.spyOn(console,"warn").mockImplementation(()=>{});
  const confirm=vi.spyOn(window,"confirm").mockReturnValue(false),at=await page();
  at.editLocal(replaySwitch.unsaved);
  expect(await at.saved(at.first)).toEqual(replaySwitch.durable);
  const result=await withDocumentSwitchCancellationV1(()=>at.replaceExample(locale),()=>"cancelled");
  expect(confirm).toHaveBeenCalledWith(wording);
  expect(result).toBe("cancelled");
  expect(at.screen()).toEqual(replaySwitch.unsaved);
  expect(at.attached()).toEqual([at.first]);
  expect(await at.saved(at.first)).toEqual(replaySwitch.durable);
 });
 it("applies an example only after explicit discard",async()=>{
  vi.spyOn(console,"error").mockImplementation(()=>{});vi.spyOn(console,"warn").mockImplementation(()=>{});
  const confirm=vi.spyOn(window,"confirm").mockReturnValue(true),at=await page();
  at.editLocal(replaySwitch.unsaved);
  expect(await withDocumentSwitchCancellationV1(()=>at.replaceExample("en"),()=>"cancelled")).toBe("applied");
  expect(confirm).toHaveBeenCalledOnce();
  expect(at.screen()).toEqual({id:"example",name:"Example",count:1});
  expect(await at.saved(at.first)).toEqual(replaySwitch.durable);
 });
 it("applies an example after a saved edit without asking",async()=>{
  const confirm=vi.spyOn(window,"confirm").mockReturnValue(false),at=await page();
  await at.edit({count:13});
  expect(await withDocumentSwitchCancellationV1(()=>at.replaceExample("en"),()=>"cancelled")).toBe("applied");
  expect(confirm).not.toHaveBeenCalled();
  expect((await at.saved(at.first)).count).toBe(13);
 });
 it("does not turn a real failure into a cancellation",async()=>{
  const error=new Error("failure");
  await expect(withDocumentSwitchCancellationV1(async()=>{throw error;},()=>"cancelled")).rejects.toBe(error);
 });
});

describe("actual shell example action cancellation",()=>{
 const mountAction=(at:Awaited<ReturnType<typeof page>>, beforeDispatch?: () => Promise<void>)=>{
  const notice=vi.fn(),run=vi.fn(async()=>({kind:"applied"}));
  const core={
   session:null,hostMode:false,mobile:false,panel:null,loadedPlugins:[],primaryPluginId:"s.law",
   documents:at.shell,exampleOptionsRef:{current:[]},activeWindowIdRef:{current:null},
   mountedWindowOwnersRef:{current:new Map([["drawing-composite", Symbol("drawing-composite")]])},spawnedIdsRef:{current:new Map()},contributorInstancesRef:{current:new Map()},
   inputLedgerRef:{current:createInputLedgerV1()},refusalNoticeThrottleRef:{current:createRefusalNoticeThrottleV1()},
   openDocumentSessionsRef:{current:new Map()},uiLocaleRef:{current:"en"},showTransientNoticeRef:{current:notice},
   clipboardQueue:{run:async(_action:unknown,work:()=>Promise<unknown>)=>{await beforeDispatch?.();return work();}},
   inputBarrier:{track:()=>{}},scope:{rootRef:{current:null}},onActionRef:{current:run},
  };
  const hook=renderHook(()=>useShellActions(core as never));
  return {
   notice,
   dispatch:()=>hook.result.current.onAction({controllerId:"drawing",action:"setActiveExample",args:{exampleId:"example"}}),
   viewport:(isCurrent:()=>boolean)=>hook.result.current.onActionStable({
    controllerId:"drawing",action:"canvasViewport",args:{viewport:null,sequence:1},
    provenance:{windowId:"drawing-composite",causedBy:null,origin:"tick"},
   },{awaitCompletion:true,isCurrent,started:()=>{}}),
  };
 };
 it("keeps unsaved work and returns a quiet cancellation, not a dispatch failure",async()=>{
  const warnings=vi.spyOn(console,"warn").mockImplementation(()=>{});const errors=vi.spyOn(console,"error").mockImplementation(()=>{});
  const confirm=vi.spyOn(window,"confirm").mockReturnValue(false),at=await page();at.editLocal(replaySwitch.unsaved);
  const {notice,dispatch}=mountAction(at),outcome=await dispatch();
  expect(confirm).toHaveBeenCalledOnce();
  expect(outcome).toMatchObject({kind:"refused",reason:"not-applied",detail:"document-switch.cancelled"});
  expect(notice).not.toHaveBeenCalled();
  expect(warnings.mock.calls.flat().join(" ")).not.toContain("dispatch-failed");
  expect(errors).not.toHaveBeenCalled();
  expect(at.screen()).toEqual(replaySwitch.unsaved);
  expect(await at.saved(at.first)).toEqual(replaySwitch.durable);
 });
 it("refuses a viewport report whose document attachment retires while dispatch waits",async()=>{
  const ready=Promise.withResolvers<void>(), send=Promise.withResolvers<void>();
  const at=await page(),{notice,viewport}=mountAction(at,async()=>{ready.resolve();await send.promise;});
  let current=true;
  const outcome=viewport(()=>current);
  await ready.promise;
  current=false;
  send.resolve();
  expect(await outcome).toMatchObject({kind:"refused",reason:"owner-mismatch"});
  expect(notice).not.toHaveBeenCalled();
  expect(await at.saved(at.first)).toEqual(replaySwitch.durable);
 });
 it("still reports a real replacement failure",async()=>{
  vi.spyOn(console,"warn").mockImplementation(()=>{});vi.spyOn(console,"error").mockImplementation(()=>{});
  const at=await page();at.editLocal(replaySwitch.unsaved);at.faults.quiesce=1;
  const {notice,dispatch}=mountAction(at),outcome=await dispatch();
  expect(outcome).toMatchObject({kind:"refused",reason:"dispatch-failed"});
  expect(notice).toHaveBeenCalled();
  expect(at.screen()).toEqual(replaySwitch.unsaved);
  expect(await at.saved(at.first)).toEqual(replaySwitch.durable);
 });
});
