import * as React from "react";
import { act, cleanup, fireEvent, render, waitFor } from "@testing-library/react";
import { Blob as PlatformBlob } from "node:buffer";
import { DatabaseSync } from "node:sqlite";
import { createBrowserStoreV1, memoryRecordStoreV1 } from "../../../../../../🏪️store/🌐️browser-store/🟦️.ts";
import { browserLibraryV1 } from "../../../../../../🏪️store/🌐️browser-store/📚️library/🟦️.ts";
import cases from "./no-lock-failure.json";
import { afterEach, expect, it, vi } from "vitest";
import { documentsForShellV1, type ShellDocumentHostV1 } from "../🟦️.tsx";
afterEach(() => { cleanup(); Reflect.deleteProperty(window, "showSaveFilePicker"); vi.unstubAllGlobals(); vi.restoreAllMocks(); });
it.each(cases)("tells the user when saving an unstored drawing fails in $locale", async ({ locale, message }) => {
  vi.stubGlobal("navigator", {}); vi.stubGlobal("indexedDB", undefined); vi.stubGlobal("Blob", PlatformBlob);
  vi.spyOn(console, "error").mockImplementation(() => {});
  const write = vi.fn(async () => { throw new Error("disk failed"); });
  Object.defineProperty(window, "showSaveFilePicker", { configurable: true, value: async () => ({ createWritable: async () => ({ write, close: async () => {}, abort: async () => {} }) }) });
  const shell = documentsForShellV1({}), notify = vi.fn();
  const handle = { createApp: async () => 17, loadAppDocumentArchive: async () => {}, readAppDocumentArchive: async () => ({ parent_pack: new Uint8Array([3]), parent_spr: new Uint8Array([4]), members: [] }), readDecodedState: async () => ({ version: 1, generation: "1", incarnation: "1", revision: "0".repeat(64), references: [] }) };
  const app = { id: "test", commands: [{ id: "importFile", args: [{ id: "fileReferenceAbove", schema: { max: 193512 } }] }], io: { artifactSchema: "drawing" } };
  await shell.shellBrowserStartupV1(true, handle as never, app as never, [app as never], "en");
  shell.documentLibraryViewV1.bind({ activeKey: () => null, notify } as unknown as ShellDocumentHostV1);
  const view = render(<shell.ShellDocumentSaveStateV1 locale={locale} />);
  const save = view.getByRole("button", { name: locale === "de" ? /datei/i : /save/i });
  fireEvent.click(save);
  await waitFor(() => expect(notify).toHaveBeenCalledWith(message));
  using db = new DatabaseSync(":memory:");
  const oracle = db.prepare("select case ? when 'de' then '„Unbenannt“ konnte nicht als Datei gespeichert werden.' else '“Untitled” could not be saved as a file.' end as message").get(locale) as { message: string };
  expect(message).toBe(oracle.message);
  expect(write).toHaveBeenCalledTimes(1);
  expect(save).toBeTruthy();
});

it("does not report the old file failure against a replacement document", async () => {
  vi.stubGlobal("navigator", {}); vi.stubGlobal("indexedDB", undefined); vi.stubGlobal("Blob", PlatformBlob);
  vi.spyOn(console, "error").mockImplementation(() => {});
  const pending = Promise.withResolvers<void>(), started = Promise.withResolvers<void>();
  Object.defineProperty(window, "showSaveFilePicker", { configurable: true, value: async () => ({ createWritable: async () => ({ write: async () => { started.resolve(); await pending.promise; }, close: async () => {}, abort: async () => {} }) }) });
  const shell = documentsForShellV1({}), notify = vi.fn(); let next = 17;
  const handle = { createApp: async () => next++, loadAppDocumentArchive: async () => {}, readAppDocumentArchive: async () => ({ parent_pack: new Uint8Array([3]), parent_spr: new Uint8Array([4]), members: [] }) };
  const app = { id: "test", commands: [], io: { artifactSchema: "drawing" } };
  await shell.shellBrowserStartupV1(true, handle as never, app as never, [app as never], "en");
  shell.documentLibraryViewV1.bind({ activeKey: () => null, notify } as unknown as ShellDocumentHostV1);
  const view = render(<shell.ShellDocumentSaveStateV1 locale="en" />);
  fireEvent.click(view.getByRole("button", { name: /save/i }));
  await started.promise;
  await act(async () => { await shell.shellBrowserStartupV1(true, handle as never, app as never, [app as never], "en"); });
  await act(async () => { pending.reject(new Error("disk failed")); });
  expect(notify).not.toHaveBeenCalled();
});

it("saves and reimports an unstored snapshot with no image references without IndexedDB", async () => {
  vi.stubGlobal("navigator", {});
  vi.stubGlobal("indexedDB", undefined);
  vi.stubGlobal("Blob", PlatformBlob);
  vi.spyOn(console, "error").mockImplementation(() => {});
  let captured: Blob | undefined;
  Object.defineProperty(window, "showSaveFilePicker", { configurable: true, value: async () => ({ createWritable: async () => ({ write: async (blob: Blob) => { captured = blob; }, close: async () => {}, abort: async () => {} }) }) });
  const shell = documentsForShellV1({});
  const original = { parent_pack: new Uint8Array([3, 7]), parent_spr: new Uint8Array([4, 9]), members: [] };
  const handle = { createApp: vi.fn(async () => 17), loadAppDocumentArchive: vi.fn(), readAppDocumentArchive: vi.fn(async () => original), readDecodedState: vi.fn(async () => ({ version: 1, generation: "1", incarnation: "1", revision: "0".repeat(64), references: [] })) };
  const app = { id: "test", commands: [{ id: "importFile", args: [{ id: "fileReferenceAbove", schema: { max: 193512 } }] }], io: { artifactSchema: "drawing" } };
  await shell.shellBrowserStartupV1(true, handle as never, app as never, [app as never], "en");
  shell.documentLibraryViewV1.bind({ activeKey: () => null } as unknown as ShellDocumentHostV1);
  const view = render(<shell.ShellDocumentSaveStateV1 locale="en" />);
  fireEvent.click(view.getByRole("button", { name: /save/i }));
  await waitFor(() => expect(captured).toBeDefined());
  expect(handle.readDecodedState).toHaveBeenCalled();
  const file = new Uint8Array(await captured!.arrayBuffer());
  const store = await createBrowserStoreV1(memoryRecordStoreV1());
  const locks = { request: async (name: string, _options: unknown, run: (lock: unknown) => Promise<unknown>) => run({ name, mode: "exclusive" }) } as unknown as Pick<LockManager, "request">;
  const blobs = { get: async () => undefined, pin: async () => {}, hold: async () => [], acknowledge: async () => ({ released: 0, retained: 0 }) };
  const library = browserLibraryV1(store, blobs, () => "recovered", locks);
  const id = await library.open(file);
  expect((await library.list()).find(entry => entry.id === id)?.schema).toBe("drawing");
  const { decodeDocumentArchiveBytes } = await import("@semio-tech/framework/wire-contracts");
  const restored = decodeDocumentArchiveBytes((await store.read(id))!.bytes);
  expect(Array.from(restored.parent_pack)).toEqual([3, 7]);
  expect(Array.from(restored.parent_spr)).toEqual([4, 9]);
  store.close();
});

it.each(cases)("reports stored drawing file preparation failure in $locale",async({locale,storedMessage})=>{
 vi.stubGlobal("navigator",{});vi.spyOn(console,"error").mockImplementation(()=>{});
 const shell=documentsForShellV1({}),notify=vi.fn();
 shell.documentLibraryViewV1.bind({activeKey:()=>"drawing",notify} as unknown as ShellDocumentHostV1);
 const view=render(<shell.ShellDocumentSaveStateV1 locale={locale} status={{persisted:true,pendingMutations:0,remote:{kind:"detached"},writeFailure:{code:"browser-quota"}}}/>);
 fireEvent.click(view.getByRole("button",{name:locale==="de"?/datei/i:/save/i}));
 await waitFor(()=>expect(notify).toHaveBeenCalledWith(storedMessage));
});

it("does not report a stored file failure against a newly selected document",async()=>{
 vi.stubGlobal("navigator",{});const errors=vi.spyOn(console,"error").mockImplementation(()=>{});
 const shell=documentsForShellV1({}),notify=vi.fn();let key="first";
 shell.documentLibraryViewV1.bind({activeKey:()=>key,notify} as unknown as ShellDocumentHostV1);
 const view=render(<shell.ShellDocumentSaveStateV1 locale="en" status={{persisted:true,pendingMutations:0,remote:{kind:"detached"},writeFailure:{code:"browser-quota"}}}/>);
 fireEvent.click(view.getByRole("button",{name:/save/i}));key="second";
 await waitFor(()=>expect(errors).toHaveBeenCalled());expect(notify).not.toHaveBeenCalled();
});
