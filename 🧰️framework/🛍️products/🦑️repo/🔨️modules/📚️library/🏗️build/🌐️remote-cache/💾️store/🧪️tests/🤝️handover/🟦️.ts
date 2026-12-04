/** 🤝️ Contract: a successor that opens the directory of a serving predecessor answers at once (it reads its index behind, so the predecessor leaves in seconds instead of after a scan of minutes), answers every present entry from disk from the first moment, never collects on a partial index, holds the complete index and the pins of every entry once its scan ended, and adopts the pins the predecessor holds until it leaves, so a hand-over loses no entry and no pin. */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {CAS_POLICY_V1} from "../../../../🗄️cas/🧬️schema/🟦️.ts";
import {createCasStoreV1} from "../../../../🗄️cas/🗃️store/🟦️.ts";
import {readCasPinsV1} from "../../../../🗄️cas/📌️pins/🟦️.ts";
import {RemoteCacheStoreV1} from "../../🟦️.ts";
import {publishEntryV1} from "../🧰️entries.ts";

const scratch:string[]=[],directory=(label:string)=>{const path=mkdtempSync(join(tmpdir(),`rcache-handover-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const retention={minimumAgeMilliseconds:86400000,targetHours:48,consistencyBatch:100,dropLogBytes:1048576};
const options=(store:string,host:ReturnType<typeof createCasStoreV1>,identity:string,startupScan:"await"|"background"="await")=>({identity,directory:store,host,maximumBytes:2**30,maximumEntryBytes:2**22,maximumAgeMilliseconds:0,graceMilliseconds:50,blobBoundBytes:()=>2**30,retention,startupScan});
const publish=async(store:RemoteCacheStoreV1,name:string)=>{const row=await publishEntryV1(store,name);return {key:row.key,hash:row.hashes[0]!};};
const holder=(identity:string)=>`remote-cache-live-${identity}`;
const world=()=>createCasStoreV1({root:directory("cas"),policy:{...CAS_POLICY_V1,minAgeMs:0,partition:{lowUsedFraction:0.98,highUsedFraction:0.99,criticalUsedFraction:0.999}}});

test("the successor answers at once, serves every entry of the predecessor from disk before its scan ended, then holds every entry indexed and slotted and pins every blob, before the predecessor stops",async()=>{
 const host=world(),store=directory("store"),old=await RemoteCacheStoreV1.open(options(store,host,"old")),names=Array.from({length:12},(_,index)=>`entry${index}`),rows=[];
 for(const name of names)rows.push(await publish(old,name));
 await old.collect();
 const next=await RemoteCacheStoreV1.open(options(store,host,"next","background"));
 expect(next.usage().entries,"open answered before the directory was read").toBe(0);
 for(const row of rows)expect(await next.read("main","ac",row.key),`${row.key} from disk while the scan runs`).toBeDefined();
 await next.collect();
 expect(next.usage().evictedEntries,"no collection on a partial index").toBe(0);
 await next.indexed();
 expect(next.usage().entries).toBe(old.usage().entries);
 expect(next.usage().slotted).toBe(old.usage().slotted);
 for(const row of rows)expect(await next.read("main","ac",row.key),row.key).toBeDefined();
 const pinned=await readCasPinsV1(host.root,Date.now());
 for(const row of rows)expect(pinned.has(row.hash),row.hash).toBe(true);
 await old.close();
 for(const row of rows)expect(await next.read("main","ac",row.key),"after the predecessor left").toBeDefined();
 const after=await readCasPinsV1(host.root,Date.now());
 for(const row of rows)expect(after.get(row.hash),"pinned by the successor alone once the predecessor released its pins").toBe(holder("next"));
 await next.close();
});

test("an entry put to the predecessor after the successor opened is answered by the successor from disk, and the pins the predecessor holds are adopted, so they still hold once it left",async()=>{
 const host=world(),store=directory("store"),old=await RemoteCacheStoreV1.open(options(store,host,"old")),first=await publish(old,"first");
 const next=await RemoteCacheStoreV1.open(options(store,host,"next")),late=await publish(old,"late");
 expect(await next.read("main","ac",late.key)).toBeDefined();
 await old.pinLive();
 expect((await readCasPinsV1(host.root,Date.now())).get(late.hash),"only the predecessor pins what it put after the successor opened").toBe(holder("old"));
 expect(await next.adoptPeers()).toBeGreaterThanOrEqual(1);
 await old.close();
 const pins=await readCasPinsV1(host.root,Date.now());
 expect(first.hash).not.toBe(late.hash);
 for(const row of [first,late])expect(pins.get(row.hash),row.hash).toBe(holder("next"));
 await next.close();
 expect((await readCasPinsV1(host.root,Date.now())).size,"a closed store holds no pin").toBe(0);
});
