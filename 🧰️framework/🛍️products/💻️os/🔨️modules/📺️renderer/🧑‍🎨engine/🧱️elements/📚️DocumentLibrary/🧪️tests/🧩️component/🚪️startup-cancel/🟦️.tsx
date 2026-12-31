import { webcrypto } from "node:crypto";
import { PNG } from "pngjs";
import { fireEvent, screen } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { encodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import type { AppDefinition } from "@semio-tech/framework";
import { createBrowserStoreV1, memoryRecordStoreV1 } from "../../../../../../../🏪️store/🌐️browser-store/🟦️.ts";
import type { PluginWasmHandle } from "../../../../🔌️PluginRuntime/🟦️.tsx";
import { documentLibraryTextV1 } from "../../../🟦️.tsx";
import { documentsForShellV1 } from "../../../🪝️shell/🟦️.tsx";
import { BROWSER_LAST_DOCUMENT_KEY_V1 } from "../../../🧭️session/🟦️.ts";
import { STARTING_COVER_AFTER_MS_V1, watchStartingPreviewV1 } from "../../../🚪️starting-cover/🟦️.ts";
import corpus from "../../🧫️fixtures/startup-cancel.json";

const indexed = vi.hoisted(() => ({ open: vi.fn() }));
vi.mock("../../../../../../../🏪️store/🌐️browser-store/🗄️indexed-db/🟦️.ts", () => ({ openIndexedRecordStoreV1: indexed.open }));

class LocalChannel extends EventTarget {
  postMessage() {}
  close() {}
}

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
  localStorage.clear();
  document.querySelector("[data-semio-starting-cover]")?.remove();
});

it.each(corpus.cases)("retires a late startup after cancelling while $phase", async ({ phase, progress }) => {
  vi.stubGlobal("crypto", webcrypto);
  vi.stubGlobal("BroadcastChannel", LocalChannel);
  vi.useFakeTimers();
  const records = memoryRecordStoreV1(), store = await createBrowserStoreV1(records);

  const parent_pack = Uint8Array.from(corpus.bytes);
  const archive = encodeDocumentArchiveBytes({ parent_pack, parent_spr: new Uint8Array(), members: [] });
  await store.create(corpus.id, corpus.name, corpus.schema);
  expect(await store.write(corpus.id, archive, null, { schema: corpus.schema })).toMatchObject({ ok: true });
  localStorage.setItem(BROWSER_LAST_DOCUMENT_KEY_V1, corpus.id);
  let finishLoad = () => {};
  const finished = new Promise<void>(resolve => { finishLoad = resolve; });
  let beginLoad = (_signal: AbortSignal) => {};
  const started = new Promise<AbortSignal>(resolve => { beginLoad = resolve; });
  let openingSignal: AbortSignal | undefined;
  const delayedRecords: typeof records = {
    ...records,
    transaction: (mode, body) => records.transaction(mode, transaction => body({
      ...transaction,
      get: async (set, key) => {
        if (phase === "reading checkpoint" && set === "checkpoints" && openingSignal) {
          beginLoad(openingSignal);
          await finished;
        }
        return transaction.get(set, key);
      },
    })),
  };
  indexed.open.mockResolvedValue(delayedRecords);
  const destroyApp = vi.fn(async (_instance: number) => {}), readAppDocumentIdentity = vi.fn();
  const loadAppDocumentArchive = vi.fn(async (_id: number, packed: { parent_pack: Uint8Array }, signal: AbortSignal, report: (status: typeof corpus.progress) => void) => {
    expect([...packed.parent_pack]).toEqual(corpus.bytes);
    report?.(corpus.progress);
    beginLoad(signal);
    await finished;
  });
  const handle = {
    pluginId: "fixture",
    createApp: async (_app: string, _actor: string, signal: AbortSignal) => {
      openingSignal = signal;
      if (phase === "opening instance") {
        beginLoad(signal);
        await finished;
      }
      return 1;
    },
    destroyApp,
    loadAppDocumentArchive,
    readAppDocumentArchive: vi.fn(),
    readAppDocumentIdentity,
  } as unknown as PluginWasmHandle;
  const app = { id: "s.draw.drawing@1/*#editor", io: { artifactSchema: corpus.schema, ports: [] } } as AppDefinition;
  const shell = documentsForShellV1({});
  const opening = shell.shellBrowserStartupV1(true, handle, app, [app], corpus.locale);
  try {
    const signal = await started;
    await vi.advanceTimersByTimeAsync(STARTING_COVER_AFTER_MS_V1);
    const bar = screen.getByRole<HTMLProgressElement>("progressbar");
    expect([bar.value, bar.max]).toEqual(progress);
    if (phase === "reading archive") expect(document.querySelector("[data-semio-starting-progress-count]")?.textContent).toBe("2 of 5");
    fireEvent.click(screen.getByRole("button", { name: /cancel/i }));
    expect(signal.aborted).toBe(true);
  } finally { finishLoad(); }
  expect(await opening).toBeNull();
  expect(destroyApp.mock.calls.flat()).toEqual(corpus.result.destroyed);
  expect(loadAppDocumentArchive).toHaveBeenCalledTimes(phase === "reading archive" ? 1 : 0);
  expect(readAppDocumentIdentity).not.toHaveBeenCalled();
  expect(shell.documentLibraryViewV1.snapshot()).toMatchObject({ shown: corpus.result.shown, activeId: corpus.result.activeId, openingId: undefined });
  expect((await shell.browserDocumentTabV1()).epoch(corpus.id)).toBeUndefined();
  expect(Array.from((await store.read(corpus.id))!.bytes)).toEqual(Array.from(archive));
});


it.each([false,true])("only shows a preview for the exact saved startup archive, recovered=%s", async recovered => {
 vi.stubGlobal("crypto", webcrypto); vi.stubGlobal("BroadcastChannel", LocalChannel); vi.useFakeTimers();
 const created=vi.fn(()=>"blob:matched"), revoked=vi.fn(); vi.stubGlobal("URL",{createObjectURL:created,revokeObjectURL:revoked});
 const records=memoryRecordStoreV1(),store=await createBrowserStoreV1(records); indexed.open.mockResolvedValue(records);
 const archive=encodeDocumentArchiveBytes({parent_pack:Uint8Array.from(corpus.bytes),parent_spr:new Uint8Array(),members:[]});
 await store.create(corpus.id,corpus.name,corpus.schema); await store.write(corpus.id,archive,null,{schema:corpus.schema});
 if(recovered){const newer=encodeDocumentArchiveBytes({parent_pack:new Uint8Array([9,8,7]),parent_spr:new Uint8Array(),members:[]}); await store.write(corpus.id,newer,1);}
 const picture=new PNG({width:2,height:1}); picture.data.set([210,40,30,255,255,255,255,255]); const png=PNG.sync.write(picture); expect(PNG.sync.read(png).width).toBe(2);
 const head=await store.savedSnapshot(corpus.id); expect(await store.setThumbnailForHead(corpus.id,head!.head,new Uint8Array(png))).toBe(true);
 if(recovered){const key=JSON.stringify(["checkpoints",corpus.id,2]); records.data.set(key,{...records.data.get(key) as object,bytes:new Uint8Array([1])});}
 localStorage.setItem(BROWSER_LAST_DOCUMENT_KEY_V1,corpus.id);
 let finish!:()=>void,begin!:()=>void; const waiting=new Promise<void>(resolve=>{finish=resolve}), begun=new Promise<void>(resolve=>{begin=resolve});
 const handle={pluginId:"fixture",createApp:async()=>1,destroyApp:vi.fn(async()=>{}),loadAppDocumentArchive:vi.fn(async()=>{begin();await waiting}),readAppDocumentArchive:vi.fn(),readAppDocumentIdentity:vi.fn()} as unknown as PluginWasmHandle;
 const app={id:"s.draw.drawing@1/*#editor",io:{artifactSchema:corpus.schema,ports:[]}} as AppDefinition;
 const shell=documentsForShellV1({}),opening=shell.shellBrowserStartupV1(true,handle,app,[app],corpus.locale);
 try {
  await begun; await vi.advanceTimersByTimeAsync(STARTING_COVER_AFTER_MS_V1);
  if(!recovered){await vi.waitFor(()=>expect(created).toHaveBeenCalledOnce());expect(document.querySelector("[data-semio-starting-preview]")?.getAttribute("src")).toBe("blob:matched");}
  else expect(created).not.toHaveBeenCalled();
  fireEvent.click(screen.getByRole("button",{name:/cancel/i})); expect(document.querySelector("[data-semio-starting-preview]")).toBeNull();
 } finally { finish(); }
 expect(await opening).toBeNull(); if(!recovered)expect(revoked).toHaveBeenCalledWith("blob:matched");
});

it.each([["en", "12,345 work units processed"], ["de", "12.345 Arbeitseinheiten verarbeitet"]])("keeps the matched still only until successful %s startup", async (locale, expected) => {
 vi.stubGlobal("crypto", webcrypto); vi.stubGlobal("BroadcastChannel", LocalChannel); vi.useFakeTimers();
 const created=vi.fn(()=>"blob:matched"),revoked=vi.fn();vi.stubGlobal("URL",{createObjectURL:created,revokeObjectURL:revoked});
 const records=memoryRecordStoreV1(),store=await createBrowserStoreV1(records);indexed.open.mockResolvedValue(records);
 const archive=encodeDocumentArchiveBytes({parent_pack:Uint8Array.from(corpus.bytes),parent_spr:new Uint8Array(),members:[]});
 await store.create(corpus.id,corpus.name,corpus.schema);await store.write(corpus.id,archive,null,{schema:corpus.schema});
 const png=PNG.sync.write(new PNG({width:2,height:1})),head=(await store.savedSnapshot(corpus.id))!.head;
 expect(await store.setThumbnailForHead(corpus.id,head,new Uint8Array(png))).toBe(true);localStorage.setItem(BROWSER_LAST_DOCUMENT_KEY_V1,corpus.id);
 let finish!:()=>void,begin!:()=>void;const waiting=new Promise<void>(resolve=>{finish=resolve}),begun=new Promise<void>(resolve=>{begin=resolve});
 const handle={pluginId:"fixture",createApp:async()=>1,destroyApp:vi.fn(async()=>{}),loadAppDocumentArchive:vi.fn(async(_id: number,_archive: unknown,_signal: AbortSignal,report: (value: {completed:number;total:number})=>void)=>{report({completed:12345,total:0});begin();await waiting}),readAppDocumentArchive:vi.fn(),readAppDocumentIdentity:vi.fn(async()=>({parent_document_id:"native"}))} as unknown as PluginWasmHandle;
 const app={id:"s.draw.drawing@1/*#editor",io:{artifactSchema:corpus.schema,ports:[]}} as AppDefinition;
 const shell=documentsForShellV1({}),opening=shell.shellBrowserStartupV1(true,handle,app,[app],locale);
 try {
  await begun;await vi.advanceTimersByTimeAsync(STARTING_COVER_AFTER_MS_V1);await vi.waitFor(()=>expect(created).toHaveBeenCalledOnce());
  expect(document.querySelector("[data-semio-starting-progress-count]")?.textContent).toBe(expected);
  expect(document.querySelector("[data-semio-starting-preview]")?.getAttribute("src")).toBe("blob:matched");
 } finally {finish();}
 expect(await opening).toEqual({app,instanceId:1});expect(document.querySelector("[data-semio-starting-cover]")).toBeNull();expect(revoked).toHaveBeenCalledWith("blob:matched");
});

it("withdraws the matched still when the same store writes a newer head", async () => {
 vi.stubGlobal("crypto", webcrypto);
 const store=await createBrowserStoreV1(memoryRecordStoreV1()),archive=new Uint8Array([1,2,3]),png=new Uint8Array(PNG.sync.write(new PNG({width:2,height:1})));
 await store.write("a",archive,null);const head=(await store.savedSnapshot("a"))!.head;expect(await store.setThumbnailForHead("a",head,png)).toBe(true);
 const shown=vi.fn(),stop=watchStartingPreviewV1(store,"a",archive,new AbortController().signal,shown);
 try {
  await vi.waitFor(()=>expect(shown).toHaveBeenLastCalledWith(png));
  expect((await store.write("a",new Uint8Array([4,5,6]),head.revision)).ok).toBe(true);
  await vi.waitFor(()=>expect(shown).toHaveBeenLastCalledWith(null));
 } finally {stop();}
});

it("localizes finite and indeterminate startup progress", () => {
  expect(documentLibraryTextV1("en-US", "openingProgressExtent", { done: "2", total: "5" })).toBe("2 of 5");
  expect(documentLibraryTextV1("de-CH", "openingProgressWork", { done: "2" })).toBe("2 abgeschlossen");
});
