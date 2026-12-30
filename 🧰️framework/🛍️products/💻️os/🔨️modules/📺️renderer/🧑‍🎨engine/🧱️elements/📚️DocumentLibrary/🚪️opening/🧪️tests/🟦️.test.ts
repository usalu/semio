import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { openBrowserDocumentV1, type BrowserDocumentOpeningPortV1 } from "../🟦️.ts";
import { createBrowserDocumentWritersV1 } from "../../🗄️browser-documents/🟦️.ts";
import cases from "./cases.json" with { type: "json" };

test.each(cases)("$scenario retains only an attached and published document", async (item) => {
  const oracle = new Database(":memory:");
  oracle.run("CREATE TABLE events (seq INTEGER PRIMARY KEY, name TEXT NOT NULL)");
  const record = (name: string) => oracle.run("INSERT INTO events(name) VALUES (?)", [name]);
  const bytes = new Uint8Array([9, 8, 7]);
  const port = {
    store: {
      read: async (id: string) => { expect(id).toBe("drawing"); record("read"); return { bytes, revision: 1 }; },
      write: async () => { throw new Error("existing archive must not be overwritten"); },
    },
    start: async (schema: string) => {
      expect(schema).toBe("schema"); record("start");
      return {
        load: async (received: Uint8Array) => { expect(received).toEqual(bytes); record("load"); },
        archive: async () => { throw new Error("existing archive must not be replaced"); },
        identity: async () => { record("identity"); return "document"; },
        attach: async (identity: string, key: string) => { expect([identity, key]).toEqual(["document", "drawing"]); record("attach"); return item.attach; },
        publish: async (name: string) => { expect(name).toBe("Plan"); record("publish"); return item.publish; },
        discard: async () => { record("discard"); },
      };
    },
  } as unknown as BrowserDocumentOpeningPortV1;
  try {
    const opened = openBrowserDocumentV1(port, { id: "drawing", name: "Plan", schema: "schema" }, new AbortController().signal);
    if (item.error) await expect(opened).rejects.toThrow(item.error);
    else await expect(opened).resolves.toBeUndefined();
    const rows = oracle.query("SELECT name FROM events ORDER BY seq").all() as { name: string }[];
    expect(rows.map(row => row.name)).toEqual(item.events);
  } finally { oracle.close(); }
});


test("the current tab epoch admits only its attached program owner", async () => {
  const oracle = new Database(":memory:");
  oracle.run("CREATE TABLE owners (name TEXT PRIMARY KEY, admitted INTEGER NOT NULL)");
  let epoch: number | undefined;
  const tab = {
    epoch: () => epoch,
    claim: async () => { epoch ??= 4; return { role: "editor" as const, epoch }; },
    release: () => { epoch = undefined; },
  };
  const writers = createBrowserDocumentWritersV1(async () => tab);
  const first = { handle: {}, instanceId: 1 }, second = { handle: {}, instanceId: 2 };
  const signal = new AbortController().signal;
  let held: unknown;
  try {
    const one = await writers.open("drawing", first, signal, async binding => { held = binding; return "first"; });
    const two = await writers.open("drawing", second, signal, async () => "second");
    oracle.run("INSERT INTO owners VALUES (?, ?), (?, ?)", ["first", Number(one !== null), "second", Number(two !== null)]);
    expect(oracle.query("SELECT name FROM owners WHERE admitted = 1 ORDER BY name").all()).toEqual([{ name: "first" }]);
    await writers.release(held as Parameters<typeof writers.release>[0]);
    expect(await writers.open("drawing", second, signal, async () => "second")).toBe("second");
  } finally { oracle.close(); }
});

test("opening a newly listed document delegates its initial write to the scoped owner",async()=>{
 const events:string[]=[],bytes=new Uint8Array([5]);
 const port={store:{read:async()=>null,write:async()=>{throw Error("unscoped write");}},writeInitial:async(id:string,received:Uint8Array,schema:string)=>{expect([id,received,schema]).toEqual(["drawing",bytes,"schema"]);events.push("scoped-write");return {ok:true as const,revision:1};},start:async()=>({load:async()=>{},archive:async()=>bytes,identity:async()=>"doc",attach:async()=>true,publish:async()=>true,discard:async()=>{events.push("discard");}})};
 await openBrowserDocumentV1(port,{id:"drawing",name:"D",schema:"schema"},new AbortController().signal);expect(events).toEqual(["scoped-write"]);
});

test("the browser blob adapter forwards the caller cancellation signal",async()=>{
 const {browserLibraryBlobsV1}=await import("../🟦️.ts"),controller=new AbortController();let seen:AbortSignal|undefined;
 const port=browserLibraryBlobsV1({get:async()=>undefined,hold:async()=>[],acknowledge:async()=>({released:0,retained:0}),pin:async(_holder:string,_blobs:unknown,_options:{signal?:AbortSignal})=>{seen=_options?.signal;}} as never);
 await port.pin("holder",[],{signal:controller.signal});expect(seen).toBe(controller.signal);
});
