import {test,expect} from 'bun:test';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
const file='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🔌️actor-loading-and-replies/🧊️core-cache/🟦️.ts';
const {compileShardCore}=await import(pathToFileURL(resolve(file)).href);
const origin='https://example.test';const wasm=Uint8Array.of(0,97,115,109,1,0,0,0);
const response=()=>new Response(wasm,{headers:{'Content-Type':'application/wasm','Content-Length':String(wasm.length)}});
const url=(path:string,revision:string)=>origin+'/'+path+'.core.wasm?h='+revision.repeat(32);

test('two real loaders may delete both revisions after concurrent snapshots',async()=>{
 const entries=new Map<string,Response>();const bothPut=Promise.withResolvers<void>(),bothKeys=Promise.withResolvers<void>(),release=Promise.withResolvers<void>();let snapshots=0;
 const cache={match:async(k:string)=>entries.get(k),put:async(k:string,v:Response)=>{entries.set(k,v);if(entries.size===2)bothPut.resolve()},keys:async()=>{await bothPut.promise;const keys=[...entries.keys()].map(k=>new Request(k));if(++snapshots===2)bothKeys.resolve();await release.promise;return keys},delete:async(k:string|Request)=>entries.delete(typeof k==='string'?k:k.url)} as unknown as Cache;
 const urls=[url('pdf','a'),url('pdf','b')];const tasks=urls.map(k=>compileShardCore(k,origin,(async()=>response()) as typeof fetch,async()=>cache));
 await bothKeys.promise;release.resolve();const modules=await Promise.all(tasks);expect(modules.every(m=>m instanceof WebAssembly.Module)).toBe(true);expect([...entries.keys()]).toEqual([]);
});
test('fifth distinct core evicts an otherwise current fourth-slot peer',async()=>{
 const entries=new Map<string,Response>();for(const p of ['a','b','c','d'])entries.set(url(p,'a'),response());
 const cache={match:async(k:string)=>entries.get(k),put:async(k:string,v:Response)=>{entries.set(k,v)},keys:async()=>[...entries.keys()].map(k=>new Request(k)),delete:async(k:string|Request)=>entries.delete(typeof k==='string'?k:k.url)} as unknown as Cache;
 await compileShardCore(url('e','a'),origin,(async()=>response()) as typeof fetch,async()=>cache);
 expect(entries.size).toBe(4);expect(entries.has(url('a','a'))).toBe(false);expect(entries.has(url('e','a'))).toBe(true);
});

test('current loader bypasses no-store responses',async()=>{
 const entries=new Map<string,Response>();let fetches=0;
 const cache={match:async(k:string)=>entries.get(k)?.clone(),put:async(k:string,v:Response)=>{entries.set(k,v.clone())},keys:async()=>[...entries.keys()].map(k=>new Request(k)),delete:async(k:string|Request)=>entries.delete(typeof k==='string'?k:k.url)} as unknown as Cache;
 const fetcher=(async()=>{fetches++;return new Response(wasm,{headers:{'Content-Type':'application/wasm','Content-Length':String(wasm.length),'Cache-Control':'no-store'}})}) as typeof fetch;
 const key=url('private','a');await compileShardCore(key,origin,fetcher,async()=>cache);await compileShardCore(key,origin,fetcher,async()=>cache);
 expect(fetches).toBe(2);expect(entries.has(key)).toBe(false);
});
