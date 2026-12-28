/** ⏳️ Contract: a collection that crawls ends at its budget, keeps what it removed and starts again later until it is done; while a collection does not end, a write over the bound is refused after one bounded wait, every further write at once, and reads go on. */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {RemoteCacheStoreV1,type RemoteCacheStoreOptionsV1} from "../../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const python=testPythonV1(),scratch:string[]=[],stores:RemoteCacheStoreV1[]=[];
afterAll(async()=>{for(const store of stores)await store.close();for(const path of scratch)rmSync(path,{recursive:true,force:true});});

const key=(index:number):string=>"k"+String(index).padStart(3,"0");
const body=async function*():AsyncGenerator<Uint8Array>{yield new Uint8Array(vectors.entryBytes);};
const put=(store:RemoteCacheStoreV1,index:number)=>store.put("main","nx",key(index),body(),{mode:"keep",declaredLength:vectors.entryBytes});

async function open(entries:number,maximumEntryBytes:number,options:Partial<RemoteCacheStoreOptionsV1>):Promise<RemoteCacheStoreV1>{
 const directory=mkdtempSync(join(tmpdir(),"cache-room-"));scratch.push(directory);
 const store=await RemoteCacheStoreV1.open({directory,maximumBytes:1<<30,maximumEntryBytes,maximumAgeMilliseconds:86400000,graceMilliseconds:0,...options});stores.push(store);
 for(let index=0;index<entries;index++)expect(await put(store,index)).toBe("created");
 return store;
}

test("a crawling collection ends at its budget, keeps what it removed and goes on later until the bound holds",async()=>{
 const rules=vectors.crawl,held:number[]=[];let store:RemoteCacheStoreV1|undefined;
 store=await open(rules.entries,rules.maximumEntryBytes,{collectionBudgetMilliseconds:rules.budgetMilliseconds,collectionRestMilliseconds:rules.restMilliseconds,onStep:point=>{if(point==="before-unlink")Bun.sleepSync(rules.removalMilliseconds);},afterCollection:()=>{if(store!==undefined)held.push(store.usage().entries);}});
 store.retune(rules.boundBytes);
 for(let waited=0;waited<200&&store.usage().entries>rules.expected.mostEntries;waited++)await Bun.sleep(50);
 expect(store.usage().entries).toBeLessThanOrEqual(rules.expected.mostEntries);
 expect(store.usage().entries).toBeGreaterThanOrEqual(rules.expected.fewestEntries);
 expect(held[0]!).toBeGreaterThan(rules.expected.mostEntries);
 expect(held[0]!).toBeLessThan(rules.entries);
 expect(held.length).toBeGreaterThanOrEqual(rules.expected.minimumCollections);
},30000);

test("a write that waits for a collection which never ends is refused after one bounded wait, later writes at once, and reads go on",async()=>{
 const rules=vectors.stuck,store=await open(rules.entries,rules.maximumEntryBytes,{roomWaitMilliseconds:rules.roomWaitMilliseconds});
 const never=new Promise<void>(()=>{});store.collect=()=>never;store.retune(rules.boundBytes);
 const began=performance.now(),first=await Promise.all(Array.from({length:rules.writes},(_,index)=>put(store,100+index)));
 expect([...new Set(first)]).toEqual([rules.expected.outcome as Awaited<ReturnType<typeof put>>]);
 expect(performance.now()-began).toBeLessThan(rules.roomWaitMilliseconds+1500);
 const again=performance.now();expect(await put(store,200)).toBe("capacity");expect(performance.now()-again).toBeLessThan(rules.roomWaitMilliseconds);
 expect((await store.read("main","nx",key(0)))?.size).toBe(vectors.entryBytes);
},20000);

test.skipIf(!python)("an independent Python model allows the same range of entries",()=>{
 const answer=Bun.spawnSync([python!,"-I",join(import.meta.dir,"🐍️.py")],{stdin:new TextEncoder().encode(JSON.stringify(vectors)),stdout:"pipe",stderr:"pipe"});
 expect(new TextDecoder().decode(answer.stderr)).toBe("");
 expect(JSON.parse(new TextDecoder().decode(answer.stdout))).toEqual({fewestEntries:vectors.crawl.expected.fewestEntries,mostEntries:vectors.crawl.expected.mostEntries});
});
