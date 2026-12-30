import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./core-release-abort.json";
import {ShardCoreModules} from "./🗑️generated/o5/tree/🧰️framework/🔨️modules/🎭️actor/📮️shard-client/🧊️core-modules/🟦️.ts";
import {createPackedCoreLoaderV1} from "./🗑️generated/o5/tree/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/📥️loader/🟦️.ts";

test("last release aborts only its in-flight request",async()=>{
 const db=new Database(":memory:");try{for(const row of fixture){
  let signal!:AbortSignal;let complete!:(x:string)=>void;const gate=new Promise<string>(r=>complete=r);
  const modules=new ShardCoreModules<string>((_url,_grant,s)=>{signal=s;return gate});
  const pending=[];for(let i=0;i<row.holders;i++)pending.push(modules.acquire(`h${i}`,"/core?h=a",undefined,1));
  for(let i=0;i<row.released;i++)modules.release(`h${i}`);
  const oracle=db.query("SELECT ? - ? AS remaining, CASE WHEN ? = ? THEN 1 ELSE 0 END AS aborts").get(row.holders,row.released,row.holders,row.released) as {remaining:number;aborts:number};
  expect(modules.holders("/core?h=a",1)).toBe(oracle.remaining);expect(Number(signal.aborted)).toBe(oracle.aborts);expect(oracle.aborts).toBe(row.aborts);complete("old");await Promise.allSettled(pending);
 }}finally{db.close()}
});

test("a late completion cannot replace a reacquired generation",async()=>{
 let old!:(x:string)=>void;let fresh!:(x:string)=>void;let n=0;const jobs=[new Promise<string>(r=>old=r),new Promise<string>(r=>fresh=r)];
 const modules=new ShardCoreModules<string>(()=>jobs[n++]!);const a=modules.acquire("old","/core",undefined,1);modules.release("old");const b=modules.acquire("new","/core",undefined,1);old("old");await Promise.allSettled([a]);fresh("new");expect(await b).toBe("new");expect(modules.seeds(1)).toEqual([["/core","new"]]);expect(n).toBe(2);
});

test("a live response stream is aborted only when its final holder releases",async()=>{
 let opened!:()=>void,disconnected!:()=>void;const open=new Promise<void>(r=>opened=r),closed=new Promise<void>(r=>disconnected=r);
 const server=Bun.serve({hostname:"127.0.0.1",port:0,fetch(req){req.signal.addEventListener("abort",disconnected,{once:true});return new Response(new ReadableStream({start(c){c.enqueue(new Uint8Array([0]));opened()}}))}});
 try{
  const modules=new ShardCoreModules(async(url,_grant,signal)=>{const response=await fetch(url,{signal});const reader=response.body!.getReader();await reader.read();return reader.read()});
  const one=modules.acquire("one",server.url.href),two=modules.acquire("two",server.url.href);const settled=Promise.allSettled([one,two]);await open;modules.release("one");expect(modules.holders(server.url.href)).toBe(1);modules.release("two");await Promise.race([closed,new Promise<never>((_,r)=>setTimeout(()=>r(Error("server did not observe disconnect")),3000))]);const values=await settled;expect(values.every(x=>x.status==="rejected")).toBe(true);
 }finally{server.stop(true)}
});

test("packed part request follows its load owner's abort",async()=>{
 let opened!:()=>void,disconnected!:()=>void;const open=new Promise<void>(r=>opened=r),closed=new Promise<void>(r=>disconnected=r);
 const server=Bun.serve({hostname:"127.0.0.1",port:0,fetch(req){if(new URL(req.url).pathname==="/packed.json")return Response.json({schema:"test/v1",files:[{path:"core.wasm",bytes:8,sha256:"0".repeat(64),encoding:"gzip",encodedBytes:8,parts:[{path:"part",bytes:8,sha256:"0".repeat(64)}]}]});req.signal.addEventListener("abort",disconnected,{once:true});return new Response(new ReadableStream({start(c){c.enqueue(new Uint8Array([0]));opened()}}))}});
 const loader=createPackedCoreLoaderV1({manifestFile:"packed.json",manifestSchema:"test/v1",channel:"test",cachePrefix:"test/",parallelParts:1,attempts:1,retryDelayMs:1,stallMs:3000,cacheReadMs:10});
 try{const controller=new AbortController(),pending=loader.load(new URL("core.wasm",server.url).href,async(response)=>response.arrayBuffer(),undefined,controller.signal);const settled=Promise.allSettled([pending]);await Promise.race([open,new Promise<never>((_,r)=>setTimeout(()=>r(Error("packed part did not start")),3000))]);controller.abort();await Promise.race([closed,new Promise<never>((_,r)=>setTimeout(()=>r(Error("packed part did not disconnect")),3000))]);expect((await settled)[0]!.status).toBe("rejected")}finally{loader.close();server.stop(true)}
});
