import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { createBrowserDocumentV1, openBrowserDocumentV1, type BrowserDocumentOpeningPortV1 } from "../🟦️.ts";
import { createBrowserDocumentWritersV1 } from "../../🗄️browser-documents/🟦️.ts";
import cases from "./cases.json" with { type: "json" };
import cancellations from "./cancellation.json" with { type: "json" };

test.each(cases)("$scenario retains only an attached and published document", async (item) => {
  const oracle = new Database(":memory:");
  oracle.run("CREATE TABLE events (seq INTEGER PRIMARY KEY, name TEXT NOT NULL)");
  const controller = new AbortController();
  const record = (name: string) => {
    oracle.run("INSERT INTO events(name) VALUES (?)", [name]);
    if (item.cancelAfter === name) controller.abort(new Error("cancelled opening"));
  };
  const bytes = new Uint8Array([9, 8, 7]);
  const port: BrowserDocumentOpeningPortV1 = {
    store: {
      read: async id => {
        expect(id).toBe("drawing");
        record("read");
        return item.create || item.cancelAfter === "archive" ? null : { bytes, revision: 1, savedAt: 0, recovered: false };
      },
    },
    writeInitial: async (id, received, schema) => {
      if (!item.create) throw new Error("archive must not be overwritten");
      expect([id, received, schema]).toEqual(["drawing", bytes, "schema"]);
      record("write");
      return { ok: true, revision: 1 };
    },
    start: async schema => {
      expect(schema).toBe("schema"); record("start");
      return {
        load: async received => { expect(received).toEqual(bytes); record("load"); },
        initializeNew: async () => { record("initialize"); },
        archive: async () => { record("archive"); return bytes; },
        identity: async () => { record("identity"); return "document"; },
        attach: async (identity, key) => { expect([identity, key]).toEqual(["document", "drawing"]); record("attach"); return item.attach; },
        publish: async name => { expect(name).toBe(item.create ? "" : "Plan"); record("publish"); return item.publish; },
        discard: async () => { record("discard"); },
      };
    },
  };
  try {
    const opened = item.create
      ? createBrowserDocumentV1(port, {
        create: async () => { record("create"); return "drawing"; },
        remove: async () => { record("remove"); },
        purge: async () => { record("purge"); },
      }, "schema", controller.signal)
      : openBrowserDocumentV1(port, { id: "drawing", name: "Plan", schema: "schema" }, controller.signal);
    if (item.error) await expect(opened).rejects.toThrow(item.error);
    else await expect(opened).resolves.toBe(item.create ? "drawing" : undefined);
    const rows = oracle.query("SELECT name FROM events ORDER BY seq").all() as { name: string }[];
    expect(rows.map(row => row.name)).toEqual(item.events);
  } finally { oracle.close(); }
});

test.each(cancellations)("cancels during $phase without waiting for it", async ({ phase, beforeRelease, afterRelease }) => {
  const oracle = new Database(":memory:");
  oracle.run("CREATE TABLE events (seq INTEGER PRIMARY KEY, name TEXT NOT NULL)");
  const record = (name: string) => oracle.run("INSERT INTO events(name) VALUES (?)", [name]);
  const names = () => oracle.query<{ name: string }, []>("SELECT name FROM events ORDER BY seq").all().map(row => row.name);
  const entered = Promise.withResolvers<void>(), finish = Promise.withResolvers<void>(), discard = Promise.withResolvers<void>();
  const controller = new AbortController(), reason = new Error("cancelled opening");
  const bytes = new Uint8Array([5]);
  const hold = async (position: string) => {
    if (phase !== position) return;
    entered.resolve();
    await finish.promise;
  };
  const port: BrowserDocumentOpeningPortV1 = {
    start: async () => {
      record("start");
      await hold("guest creation");
      return {
        load: async () => { record("load"); await hold("archive load"); },
        archive: async () => { record("archive"); await hold("default archive"); return bytes; },
        identity: async () => { record("identity"); await hold("identity read"); return "document"; },
        attach: async () => { record("attach"); return true; },
        publish: async () => { record("publish"); return true; },
        discard: async () => { record("discard"); discard.resolve(); },
      };
    },
    store: { read: async () => { record("read"); await hold("checkpoint read"); return phase === "default archive" ? null : { bytes, revision: 1, savedAt: 0, recovered: false }; } },
    writeInitial: async () => { throw new Error("unexpected initial write"); },
  };
  const opened = openBrowserDocumentV1(port, { id: "drawing", name: "Plan", schema: "schema" }, controller.signal).catch((error: unknown) => error);
  try {
    await entered.promise;
    controller.abort(reason);
    const deadline = Promise.withResolvers<void>();
    const timer = setTimeout(deadline.resolve, 200);
    try { expect(await Promise.race([opened, deadline.promise])).toBe(reason); }
    finally { clearTimeout(timer); }
    expect(names()).toEqual(beforeRelease);
  } finally {
    finish.resolve();
    await opened;
    await discard.promise;
    expect(names()).toEqual(afterRelease);
    oracle.close();
  }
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
