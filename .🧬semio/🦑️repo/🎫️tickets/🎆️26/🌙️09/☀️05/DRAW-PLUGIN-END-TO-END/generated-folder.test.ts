import Ajv2020 from "ajv/dist/2020";
import fixture from "./generated-folder.json";
import schema from "./generated-folder.schema.json";
import { expect, test } from "bun:test";
import { canKeepGeneratedFolderArtifactV1, publishGeneratedFolderArtifactV1, recordGeneratedFolderCatalogV1, recoverGeneratedFolderArtifactsV1, generatedFolderCatalogReadyV1, setGeneratedFolderCatalogReadyV1, notifyGeneratedFolderPublicationPendingV1, GENERATED_FOLDER_PUBLICATION_PENDING_V1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗂️local-catalog/📥️artifact/generated-folder.ts";
import { localArtifactFolderPathV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗂️local-catalog/📥️artifact/🟦️.ts";

test("publication waits for catalog confirmation and preserves conflicting heads", async () => {
 expect(new Ajv2020({strict:true}).validate(schema, fixture)).toBe(true);
 const path = await localArtifactFolderPathV1("/@browser", "document");
 const document = { documentId: "document", schema: "example", name: "Name", storage: "folder" as const, target: path!, admittedAtMs: 42, surface: { pluginId: "plugin", appId: "app" } };
 const head = { key: `${path}\ndocument`, path: path!, documentId: "document", format: 1, bytes: 10, savedAtMs: 42, generation: "generation", publicationState: "pending" as const, pendingPublication: JSON.stringify(document) };
 let catalog = { documents: [] as typeof document[] }, completed = 0, ready = false, writes = 0;
 const port = { ready: () => ready, catalog: () => catalog, record: async () => { writes++; return null; }, complete: async () => { completed++; return true; } };
 expect(canKeepGeneratedFolderArtifactV1("/@browser")).toBe(true);
 expect(canKeepGeneratedFolderArtifactV1("/native")).toBe(false);
 expect(canKeepGeneratedFolderArtifactV1("/@browser/../other")).toBe(false);
 expect(await publishGeneratedFolderArtifactV1(head, "/@browser", port)).toBe(false);
 expect(completed).toBe(0);
 expect(writes).toBe(0);
 catalog = { documents: [{ ...document, name: "persisted" }] };
 ready = true;
 expect(await publishGeneratedFolderArtifactV1(head, "/@browser", port)).toBe(false);
 expect(writes).toBe(0);
 catalog = { documents: [] };
 const admitted = { ...port, record: async () => (catalog = { documents: [document] }) };
 expect(await recordGeneratedFolderCatalogV1(head, "/@browser", admitted)).toBe(true);
 expect(completed).toBe(0);
 expect(await publishGeneratedFolderArtifactV1(head, "/@browser", admitted)).toBe(true);
 expect(completed).toBe(1);
 expect(await publishGeneratedFolderArtifactV1({ ...head, generation: "" }, "/@browser", admitted)).toBe(false);
 expect(await publishGeneratedFolderArtifactV1({ ...head, path: "/@browser/other" }, "/@browser", admitted)).toBe(false);
 catalog = { documents: [{ ...document, name: "other" }] };
 expect(await publishGeneratedFolderArtifactV1(head, "/@browser", admitted)).toBe(false);
 expect(completed).toBe(1);
});


test("pending notification emits the shared recovery event", () => {
 const old = globalThis.dispatchEvent;
 const events: string[] = [];
 try {
  globalThis.dispatchEvent = ((event: Event) => { events.push(event.type); return true; }) as typeof globalThis.dispatchEvent;
  notifyGeneratedFolderPublicationPendingV1();
  expect(events).toEqual([GENERATED_FOLDER_PUBLICATION_PENDING_V1]);
 } finally { globalThis.dispatchEvent = old; }
});


test("recovery waits for readiness and consumes paged pending heads under publication lock", async () => {
 const events = new EventTarget(), oldAdd = globalThis.addEventListener, oldDispatch = globalThis.dispatchEvent;
 globalThis.addEventListener = events.addEventListener.bind(events) as typeof globalThis.addEventListener;
 globalThis.dispatchEvent = events.dispatchEvent.bind(events) as typeof globalThis.dispatchEvent;
 const abort = new AbortController();
 try {
  const path = await localArtifactFolderPathV1("/@browser", "document");
  const document = {documentId:"document",schema:"example",name:"Name",storage:"folder" as const,target:path!,admittedAtMs:42,surface:{pluginId:"plugin",appId:"app"}};
  const head = {key:`${path}\ndocument`,path:path!,documentId:"document",format:1,bytes:10,savedAtMs:42,generation:"g",publicationState:"pending" as const,pendingPublication:JSON.stringify(document)};
  let ready=false, scans=0, locks=0, records=0, catalog={documents:[] as typeof document[]};
  const source = { async *pendingPublications() { scans++; yield head; }, async publishPending(_path:string,_id:string,_generation:string,publish:(value:typeof head)=>Promise<boolean>) { locks++; return publish(head); } };
  const port = {ready:()=>ready,catalog:()=>catalog,record:async()=>{records++;return catalog={documents:[document]};}};
  recoverGeneratedFolderArtifactsV1("/@browser",abort.signal,port,source as any);
  await new Promise(resolve=>setTimeout(resolve,0)); expect(scans).toBe(0);
  ready=true; notifyGeneratedFolderPublicationPendingV1(); await new Promise(resolve=>setTimeout(resolve,0));
  expect([scans,locks,records]).toEqual([1,1,1]);
 } finally {abort.abort();globalThis.addEventListener=oldAdd;globalThis.dispatchEvent=oldDispatch;}
});


test("direct publication requires the current catalog readback owner", async () => {
 const path=await localArtifactFolderPathV1("/@browser","document");
 const document={documentId:"document",schema:"example",name:"Name",storage:"folder" as const,target:path!,admittedAtMs:42,surface:{pluginId:"plugin",appId:"app"}};
 const head={key:`${path}\ndocument`,path:path!,documentId:"document",format:1,bytes:10,savedAtMs:42,generation:"g",publicationState:"pending" as const,pendingPublication:JSON.stringify(document)};
 const owner="client-a";let current=owner,writes=0,catalog={documents:[] as typeof document[]};
 const port={ready:()=>current===owner&&generatedFolderCatalogReadyV1(owner),catalog:()=>catalog,record:async()=>{writes++;return catalog={documents:[document]};}};
 try {
  expect(await recordGeneratedFolderCatalogV1(head,"/@browser",port)).toBe(false);expect(writes).toBe(0);
  setGeneratedFolderCatalogReadyV1("client-b",true);expect(await recordGeneratedFolderCatalogV1(head,"/@browser",port)).toBe(false);
  setGeneratedFolderCatalogReadyV1(owner,true);expect(await recordGeneratedFolderCatalogV1(head,"/@browser",port)).toBe(true);expect(writes).toBe(1);
  current="client-b";expect(await recordGeneratedFolderCatalogV1(head,"/@browser",port)).toBe(false);
  current=owner;setGeneratedFolderCatalogReadyV1(owner,false);expect(await recordGeneratedFolderCatalogV1(head,"/@browser",port)).toBe(false);
 } finally {setGeneratedFolderCatalogReadyV1(owner,false);setGeneratedFolderCatalogReadyV1("client-b",false);}
});
