import {test, expect, mock} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import {PLUGIN_WORKER_CAPABILITY_V1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/👷️capability/🟦️.ts";
const cases=JSON.parse(readFileSync(new URL("./plugin-worker-capability-cases.json",import.meta.url),"utf8"));
mock.module("semio:blake3",()=>({blake3Hex:()=>{throw new Error("hash is outside this message test");}}));
test("both worker responders accept only the exact capability message",async()=>{
 const original=(globalThis as any).addEventListener;const handlers:Record<string,((e:any)=>void)[]>={};(globalThis as any).addEventListener=(name:string,handler:(e:any)=>void)=>{(handlers[name]??=[]).push(handler);};
 try{
  await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/👷️service-worker/🟦️.ts");
  await import("../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🗄️browser-storage/storage-worker.ts");
  expect(handlers.message).toHaveLength(2);const db=new Database(":memory:");try{
   const oracle=db.query("SELECT CASE WHEN typeof(?) = 'text' AND ? = ? COLLATE BINARY THEN 1 ELSE 0 END AS reply");
   for(const row of cases){const input=typeof row.message==="string"?row.message:null;expect(Boolean((oracle.get(input,input,PLUGIN_WORKER_CAPABILITY_V1) as {reply:number}).reply)).toBe(row.reply);for(const handle of handlers.message!){const output:unknown[]=[];handle({data:row.message,ports:[{postMessage:(v:unknown)=>output.push(v)}],waitUntil:()=>{throw new Error("unexpected asynchronous action")}});expect(output).toEqual(row.reply?[true]:[]);}}
   for(const handle of handlers.message!)expect(()=>handle({data:PLUGIN_WORKER_CAPABILITY_V1,ports:[]})).not.toThrow();
  }finally{db.close();}
 }finally{(globalThis as any).addEventListener=original;}
});
