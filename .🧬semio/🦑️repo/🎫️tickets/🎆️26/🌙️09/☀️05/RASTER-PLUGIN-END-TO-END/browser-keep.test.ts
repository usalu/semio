import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import fixture from "./browser-keep-fixture.json" with { type: "json" };
const file="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🪝️shell/🟦️.tsx";
const source=()=>readFileSync(file,"utf8");
const compile=(code:string,names:string[],values:unknown[])=>new Function(...names, new Bun.Transpiler({loader:"tsx"}).transformSync(code))(...values);

test("browser store choice honors the explicit directory",()=>{
 const line=source().split("\n").find(x=>x.startsWith("export const shellBrowserDocumentsV1 ="))!;
 const fn=compile(line.replace("export const", "const")+"\nreturn shellBrowserDocumentsV1;",[],[]);
 for(const row of fixture.flag)expect(fn(row.flag,row.dir??undefined)).toBe(row.expected);
});

test("keep preserves byte references and rolls back a retired or cancelled program",async()=>{
 const s=source(), start=s.indexOf("export async function keepInBrowserV1"), end=s.indexOf("/** 📥️ Keeps a program",start);
 expect(start).toBeGreaterThan(-1); expect(end).toBeGreaterThan(start);
 const code=s.slice(start,end).replace("export async function", "async function")+"\nreturn keepInBrowserV1;";
 for(const scenario of ["success","cancel","retired","retired-before-attach","retired-in-queue"] as const){
  const events:string[]=[], controller=new AbortController();let current=true;
  const lib={create:async()=>{events.push("create");return "key"},remove:async()=>{events.push("remove")},purge:async()=>{events.push("purge")}};
  const store={write:async(_key:unknown,_bytes:unknown,_revision:unknown,options:any)=>{events.push("write:"+options.references[0]);return {ok:true}}};
  const writers={open:async(_key:unknown,_owner:unknown,_signal:unknown,attach:any)=>{events.push("writer-open");if(scenario==="retired-in-queue")current=false;return attach({kind:"browser",key:"key",epoch:1})},release:async()=>{events.push("release")}};
  const names=["browserSession","archiveDeclaresByteFilesV1","readArchiveByteReferencesV1","decodeDocumentArchiveBytes","storedReferenceLine","keepBrowserImagesV1","archiveByteFileStoreV1","browserDocumentWritersV1"];
  const values=[async()=>({store,library:lib}),()=>true,async()=>{events.push("read-refs");return ["ref-a"]},(x:unknown)=>x,()=>"line",async()=>{events.push("keep-images");return ["ref-a"]},()=>({}),writers];
  const keep=compile(code,names,values);
  const port={handle:{},app:{},instanceId:1,name:"a",schema:"x",signal:controller.signal,current:()=>current,archive:async()=>{events.push("archive");if(scenario==="cancel")controller.abort();return new Uint8Array([1])},identity:async()=>{events.push("identity");if(scenario==="retired-before-attach")current=false;return "doc"},attach:async()=>{events.push("attach");if(scenario==="retired")current=false;return {id:"receipt"}},close:async()=>{events.push("close")}};
  if(scenario==="success"){await keep(port);events.push("return")}else await expect(keep(port)).rejects.toThrow();
  expect(events).toEqual(fixture[scenario]);
 }
});
