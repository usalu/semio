/** 📂️ Law: a picker is only given extensions the browser takes, a picker that cannot open is replaced by the upload field or a
 * download, and cancelling stays cancelling. */
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import cancellation from "./picker-cancellation.json" with { type: "json" };
import saveSequence from "./save-sequence.json" with { type: "json" };
import { openBrowserFileV1, waitForBrowserFileV1, pickerExtensionV1, pickerTypesV1, saveBrowserFileV1, savePreparedBrowserFileV1, type FileKindV1 } from "../🟦️.ts";

const own: FileKindV1 = { description: "Drawing", mime: "application/x-semio-document", extension: ".semio-document" };
const svg: FileKindV1 = { description: "SVG", mime: "image/svg+xml", extension: ".svg" };
const fault = (name: string) => Object.assign(new Error(name), { name });

const page = (failure: Error) => {
  const given: unknown[] = [], clicked: string[] = [];
  const element = () => {
    const listeners = new Map<string, () => void>(), node = { type: "", accept: "", href: "", download: "", files: [] as File[], addEventListener: (name: string, run: () => void) => void listeners.set(name, run), removeEventListener: (name: string) => void listeners.delete(name), remove: () => {}, click: () => { clicked.push(node.download || node.accept); listeners.get("cancel")?.(); } };
    return node;
  };
  const refuse = async (options: unknown) => { given.push(options); throw failure; };
  return { host: { document: { createElement: element, body: { append: () => {} } } as unknown as Document, showOpenFilePicker: refuse, showSaveFilePicker: refuse }, given, clicked };
};

test("every extension a picker gets is one it takes", () => {
  expect([".svg", ".semio", ".tar.gz", ".c++", ".semio-document", ".a_b", "svg", ".end.", ".0123456789abcdef"].map(pickerExtensionV1)).toEqual([true, true, true, true, false, false, false, false, false]);
  for (const kinds of [[own], [svg], [svg, own]]) for (const type of pickerTypesV1(kinds).types ?? []) for (const extensions of Object.values(type.accept)) expect(extensions.every(pickerExtensionV1)).toBe(true);
  expect([pickerTypesV1([own]), pickerTypesV1([svg]).types?.length]).toEqual([{}, 1]);
});

test("a picker that does not open gives way to the upload field and the download", async () => {
  const run = page(fault("TypeError"));
  expect(await openBrowserFileV1(run.host, [own])).toBeNull();
  expect(await saveBrowserFileV1(run.host, "a", new Uint8Array([1]), own)).toBe(true);
  expect(run.clicked).toEqual([".semio-document", "a.semio-document"]);
  expect(run.given).toEqual([{ multiple: false }, { suggestedName: "a.semio-document" }]);
});

test("a cancelled picker stays cancelled", async () => {
  const run = page(fault("AbortError"));
  expect([await openBrowserFileV1(run.host, [own]), await saveBrowserFileV1(run.host, "a", new Uint8Array([1]), own), run.clicked]).toEqual([null, false, []]);
});


for (const row of cancellation) test(`an aborted ${row.phase} picker settles and ignores late data`, async () => {
  const selected = Promise.withResolvers<readonly {getFile():Promise<File>}[]>(), read = Promise.withResolvers<ArrayBuffer>(), reading = Promise.withResolvers<void>();
  const controller = new AbortController(); let fileReads = 0, bytesReads = 0, removed = 0, listeners = 0;
  class Input extends EventTarget {
    type = ""; accept = ""; files: File[] = [];
    override addEventListener(type: string, callback: EventListenerOrEventListenerObject | null, options?: AddEventListenerOptions | boolean) { listeners++; super.addEventListener(type, callback, options); }
    override removeEventListener(type: string, callback: EventListenerOrEventListenerObject | null, options?: EventListenerOptions | boolean) { listeners--; super.removeEventListener(type, callback, options); }
    click() {} remove() { removed++; }
  }
  const input = new Input();
  const file = { name:"late.semio-document", arrayBuffer: () => { bytesReads++; reading.resolve(); return read.promise; } } as File;
  const host = { document: { createElement: () => input } as unknown as Document, ...(row.phase === "fallback" ? {} : {showOpenFilePicker: () => selected.promise}) };
  const pending = openBrowserFileV1(host, [own], controller.signal);
  if (row.phase === "reading") { selected.resolve([{getFile: async () => { fileReads++; return file; }}]); await reading.promise; }
  controller.abort();
  const value = await Promise.race([pending, new Promise((_, reject) => setTimeout(() => reject(Error("picker did not cancel")), 100))]);
  using db = new Database(":memory:");
  const expected = db.query("select null as result").get() as {result:null};
  expect(value).toEqual(expected.result); expect(value).toEqual(row.result);
  selected.resolve([{getFile: async () => { fileReads++; return file; }}]);
  read.resolve(new Uint8Array([1]).buffer);
  input.files = [file]; input.dispatchEvent(new Event("change"));
  await Promise.resolve(); await Promise.resolve();
  if (row.phase === "native") expect(fileReads).toBe(0);
  if (row.phase === "fallback") { expect(listeners).toBe(0); expect(removed).toBe(1); expect(bytesReads).toBe(0); }
});


test("an already cancelled request never opens a picker", async () => {
  const controller = new AbortController(); controller.abort(); let calls = 0;
  const host = { document: {} as Document, showOpenFilePicker: async () => { calls++; return []; } };
  expect(await openBrowserFileV1(host, [own], controller.signal)).toBeNull();
  expect(calls).toBe(0);
});


test("file waiting preserves real failures and ignores late rejection after cancellation",async()=>{
 const failure=new Error("storage refused"),controller=new AbortController(),pending=Promise.withResolvers<string>();
 const waiting=waitForBrowserFileV1(pending.promise,controller.signal);controller.abort();expect(await waiting).toBeNull();pending.reject(failure);await Promise.resolve();
 await expect(waitForBrowserFileV1(Promise.reject(failure),new AbortController().signal)).rejects.toBe(failure);
 expect(await waitForBrowserFileV1(Promise.resolve("picked"))).toBe("picked");
});

test("save destination precedes preparation and cancellation rejects late selection", async () => {
 const selected=Promise.withResolvers<{createWritable():Promise<{write(data:Blob):Promise<void>;close():Promise<void>;abort():Promise<void>}>}>();
 const controller=new AbortController(), events:string[]=[];
 const host={document:{} as Document,showSaveFilePicker:()=>{events.push("picker");return selected.promise;}};
 const pending=savePreparedBrowserFileV1(host,"drawing",async()=>{events.push("prepare");return Uint8Array.of(1);},own,controller.signal,()=>events.push("write"));
 expect(events).toEqual(saveSequence.cancelledBeforeSelection);controller.abort();expect(await pending).toBe(false);
 selected.resolve({createWritable:async()=>{events.push("create");return {write:async()=>{},close:async()=>{},abort:async()=>{}};}});
 await Promise.resolve();await Promise.resolve();
 using db=new Database(":memory:");const oracle=db.query("select 'picker' as stage").get() as {stage:string};expect(events).toEqual([oracle.stage]);expect(events).toEqual(saveSequence.cancelledBeforeSelection);
});

test("save destination cancellation does not prepare and write failure aborts",async()=>{
 let prepares=0,aborts=0;
 const denied={document:{} as Document,showSaveFilePicker:async()=>{throw fault("AbortError");}};
 expect(await savePreparedBrowserFileV1(denied,"drawing",async()=>{prepares++;return Uint8Array.of(1);},own)).toBe(false);expect(prepares).toBe(0);
 const failure=Error("write failed"), host={document:{} as Document,showSaveFilePicker:async()=>({createWritable:async()=>({write:async()=>{throw failure;},close:async()=>{},abort:async()=>{aborts++;}})})};
 await expect(savePreparedBrowserFileV1(host,"drawing",async()=>Uint8Array.of(1),own)).rejects.toBe(failure);expect(aborts).toBe(1);
});

test("successful save prepares only after the picker selects a destination",async()=>{
 const events:string[]=[], host={document:{} as Document,showSaveFilePicker:async()=>{events.push("picker");return {createWritable:async()=>({write:async()=>{},close:async()=>{},abort:async()=>{}})};}};
 expect(await savePreparedBrowserFileV1(host,"drawing",async()=>{events.push("prepare");return Uint8Array.of(1);},own,undefined,()=>events.push("write"))).toBe(true);
 using db=new Database(":memory:");const rows=db.query("select 'picker' as stage union all select 'prepare' union all select 'write'").all() as {stage:string}[];
 expect(events).toEqual(saveSequence.success);expect(events).toEqual(rows.map(row=>row.stage));
});

test("preparation failure and cancellation do not create or write a file",async()=>{
 const pending=Promise.withResolvers<Uint8Array>(),controller=new AbortController();let writes=0,creates=0;
 const host={document:{} as Document,showSaveFilePicker:async()=>({createWritable:async()=>{creates++;return {write:async()=>{writes++;},close:async()=>{},abort:async()=>{}};}})};
 const saved=savePreparedBrowserFileV1(host,"drawing",()=>pending.promise,own,controller.signal);await Promise.resolve();controller.abort();expect(await saved).toBe(false);pending.resolve(Uint8Array.of(1));await Promise.resolve();expect([creates,writes]).toEqual([0,0]);
 const failure=Error("archive failed");await expect(savePreparedBrowserFileV1(host,"drawing",async()=>{throw failure;},own)).rejects.toBe(failure);expect([creates,writes]).toEqual([0,0]);
});
