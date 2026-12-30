import {test,expect} from 'bun:test';
import {readFileSync} from 'node:fs';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {hasNoStore} from './core-cache-no-store-candidate.ts';
const file='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🔌️actor-loading-and-replies/🧊️core-cache/🟦️.ts';
const {compileShardCore}=await import(pathToFileURL(resolve(file)).href);
const source=compileShardCore.toString();
const serialized=new Function('return ('+source+')')() as typeof compileShardCore;
const cases=JSON.parse(readFileSync(new URL('./core-cache-no-store.cases.json',import.meta.url),'utf8'));
const origin='https://example.test',key=origin+'/pdf.core.wasm?h='+'a'.repeat(32),wasm=Uint8Array.of(0,97,115,109,1,0,0,0);
const response=(cc:string)=>new Response(wasm,{headers:{'Content-Type':'application/wasm','Content-Length':String(wasm.length),'Cache-Control':cc}});
function fixture(initial?:string,network='no-store'){
 const entries=new Map<string,Response>();if(initial)entries.set(key,response(initial));let fetches=0,puts=0;const modes:string[]=[];
 const cache={match:async(k:string)=>entries.get(k)?.clone(),put:async(k:string,v:Response)=>{puts++;entries.set(k,v.clone())},keys:async()=>[...entries.keys()].map(k=>new Request(k)),delete:async(k:string|Request)=>entries.delete(typeof k==='string'?k:k.url)} as unknown as Cache;
 const fetcher=(async(_:unknown,options?:RequestInit)=>{fetches++;modes.push(options?.cache??'default');return response(network)}) as typeof fetch;
 return {entries,cache,fetcher,counts:()=>({fetches,puts,modes})};
}
test('directive vectors match names not quoted extension values',()=>{for(const row of cases)expect(hasNoStore(row.header),String(row.header)).toBe(row.blocked)});
for(const [label,loader] of [['direct',compileShardCore],['serialized worker',serialized]] as const){
 test(label+' honors directive vectors and repeated loads',async()=>{
  for(const row of cases){
   const h=fixture(undefined,row.header??'');await loader(key,origin,h.fetcher,async()=>h.cache);await loader(key,origin,h.fetcher,async()=>h.cache);
   expect(h.counts().fetches,String(row.header)).toBe(row.blocked?2:1);expect(h.counts().puts,String(row.header)).toBe(row.blocked?0:1);
  }
 });
 test(label+' bypasses existing no-store entry without destructive deletion',async()=>{
  const h=fixture('PUBLIC, No-StOrE','no-store');await loader(key,origin,h.fetcher,async()=>h.cache);await loader(key,origin,h.fetcher,async()=>h.cache);
  expect(h.counts()).toEqual({fetches:2,puts:0,modes:['reload','reload']});expect(h.entries.has(key)).toBe(true);
 });
}
