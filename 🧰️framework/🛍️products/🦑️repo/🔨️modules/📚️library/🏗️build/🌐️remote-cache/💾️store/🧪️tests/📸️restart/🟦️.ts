/** 📸️ Contract: a restart costs the changes. The store writes the snapshot of its index when it closes and a successor takes it in as the first walk of the directory, so the scan lists the names, forgets what left, learns what is new and reads no file it holds already; a snapshot that is older than the full scan interval, damaged or missing gives a full scan as before. The pins of a generation that died without closing are inherited by the next generation from the file written at every pin pass.
 * @see ../../../📸️snapshot/🧬️schema/🔣️.json */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,unlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {CAS_POLICY_V1} from "../../../../🗄️cas/🧬️schema/🟦️.ts";
import {createCasStoreV1} from "../../../../🗄️cas/🗃️store/🟦️.ts";
import {readCasPinsV1} from "../../../../🗄️cas/📌️pins/🟦️.ts";
import {remoteCacheMetaPathV1} from "../../../🏷️retention/🟦️.ts";
import {RemoteCacheStoreV1} from "../../🟦️.ts";
import {actionResultOfV1,bodyV1,publishEntryV1,sha256V1} from "../🧰️entries.ts";

const scratch:string[]=[],directory=(label:string)=>{const path=mkdtempSync(join(tmpdir(),`rcache-restart-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const retention={minimumAgeMilliseconds:86400000,targetHours:48,consistencyBatch:100,dropLogBytes:1048576};
const base=(store:string)=>({directory:store,maximumBytes:2**30,maximumEntryBytes:2**22,maximumAgeMilliseconds:0});

const slotted=async(store:RemoteCacheStoreV1,name:string)=>{
 const blob=new TextEncoder().encode(`${name}-`.repeat(40)),hash=sha256V1(blob),result=actionResultOfV1([blob]),key=sha256V1(new TextEncoder().encode("ac-"+name));
 await store.put("main","cas",hash,bodyV1(blob),{mode:"content",verify:true,declaredLength:blob.length});
 await store.put("main","ac",key,bodyV1(result),{mode:"replace",declaredLength:result.length,slot:{slot:key,refs:[hash]}});
 return `main/ac/${key.slice(0,2)}/${key}`;
};

const lived=async(extra:Readonly<{snapshotMilliseconds?:number;fullScanMilliseconds?:number}>={})=>{
 const store=directory("store"),first=await RemoteCacheStoreV1.open(base(store));
 const kept=await slotted(first,"kept"),gone=await slotted(first,"gone");
 await first.refresh();await first.close();
 return {store,kept,gone,root:first.root,open:()=>RemoteCacheStoreV1.open({...base(store),...extra})};
};

test("the successor takes the snapshot in: it learns what is new, forgets what left and reads no file it holds, an unreadable sidecar of a held entry stays as the predecessor knew it",async()=>{
 const run=await lived(),before=(await RemoteCacheStoreV1.open(base(run.store)));
 const entries=before.usage().entries,slottedBefore=before.usage().slotted;await before.close();
 expect(slottedBefore).toBe(2);
 writeFileSync(remoteCacheMetaPathV1(run.root,run.kept),"not json");
 unlinkSync(join(run.root,...run.gone.split("/")));
 const added=`main/nx/aa/${"a".repeat(30)}`;mkdirSync(dirname(join(run.root,...added.split("/"))),{recursive:true});writeFileSync(join(run.root,...added.split("/")),"hello");
 await Bun.sleep(5);
 const next=await run.open();
 expect(next.contains("main","nx","a".repeat(30))).toBe(true);
 expect(next.contains("main","ac",run.gone.split("/")[3]!)).toBe(false);
 expect(next.usage().entries).toBe(entries);
 expect(next.usage().slotted,"the sidecar of the removed entry went, the unreadable one was not read again").toBe(1);
 await next.close();
});

test("a snapshot older than the full scan interval is taken in for its names and a full scan follows: the unreadable sidecar is read again",async()=>{
 const run=await lived({fullScanMilliseconds:1});
 writeFileSync(remoteCacheMetaPathV1(run.root,run.kept),"not json");
 await Bun.sleep(5);
 const next=await run.open();
 expect(next.usage().slotted).toBe(1);
 await next.close();
});

test("a damaged snapshot is dropped whole and the directory is read in full",async()=>{
 const run=await lived();
 writeFileSync(join(run.root,".retention","index.snapshot.jsonl"),`{"version":1,"savedAt":1}\n["main/cas/ab/x",1,2]\n`);
 writeFileSync(remoteCacheMetaPathV1(run.root,run.kept),"not json");
 const next=await run.open();
 expect(next.contains("main","cas","x"),"no row of the damaged snapshot stays").toBe(false);
 expect(next.usage().entries).toBe(4);
 expect(next.usage().slotted,"a full read finds the unreadable sidecar").toBe(1);
 await next.close();
});

test("with the snapshot off the store writes none and reads in full",async()=>{
 const store=directory("store"),first=await RemoteCacheStoreV1.open({...base(store),snapshotMilliseconds:0});
 await slotted(first,"one");await first.refresh();await first.close();
 expect(await Bun.file(join(first.root,".retention","index.snapshot.jsonl")).exists()).toBe(false);
});

test("the next generation inherits the pins of a generation that died: written at the pin pass, adopted before the index is read, though its holder is gone",async()=>{
 const host=createCasStoreV1({root:directory("cas"),policy:{...CAS_POLICY_V1,minAgeMs:0,partition:{lowUsedFraction:0.98,highUsedFraction:0.99,criticalUsedFraction:0.999}}}),store=directory("store");
 const options=(identity:string,startupScan:"await"|"background")=>({...base(store),identity,host,graceMilliseconds:50,retention,startupScan,blobBoundBytes:()=>2**30});
 const old=await RemoteCacheStoreV1.open(options("old","await")),row=await publishEntryV1(old,"inherited");
 await old.pinLive();
 expect((await readCasPinsV1(host.root,Date.now())).get(row.hashes[0]!)).toBe("remote-cache-live-old");
 await host.release("remote-cache-live-old");
 expect((await readCasPinsV1(host.root,Date.now())).has(row.hashes[0]!),"the pins of the dead generation are gone").toBe(false);
 const next=await RemoteCacheStoreV1.open(options("next","background"));
 expect((await readCasPinsV1(host.root,Date.now())).get(row.hashes[0]!),"inherited at open, before the index was read").toBe("remote-cache-live-next");
 await next.indexed();await next.close();await old.close();
});

test("inherited pins count against the blob bound together with the pins of the entries, newest first: a successor whose bound holds three of six blobs inherits the three newest and drops the oldest",async()=>{
 const host=createCasStoreV1({root:directory("cas"),policy:{...CAS_POLICY_V1,minAgeMs:0,partition:{lowUsedFraction:0.98,highUsedFraction:0.99,criticalUsedFraction:0.999}}}),store=directory("store");
 const options=(identity:string,bound:number)=>({...base(store),identity,host,graceMilliseconds:50,retention,startupScan:"background" as const,blobBoundBytes:()=>bound});
 const old=await RemoteCacheStoreV1.open(options("old",2**30)),rows=[];
 for(let at=0;at<6;at++){rows.push(await publishEntryV1(old,`e${at}`));await Bun.sleep(4);}
 await old.pinLive();
 const pinned=await readCasPinsV1(host.root,Date.now());
 for(const row of rows)expect(pinned.has(row.hashes[0]!)).toBe(true);
 await host.release("remote-cache-live-old");
 const size=new TextEncoder().encode("e0-0-".repeat(30)).length,next=await RemoteCacheStoreV1.open(options("next",3*size));
 const after=await readCasPinsV1(host.root,Date.now());
 expect(rows.map(row=>after.get(row.hashes[0]!)),"the three oldest are not inherited, the three newest are").toEqual([undefined,undefined,undefined,"remote-cache-live-next","remote-cache-live-next","remote-cache-live-next"]);
 await next.indexed();await next.close();await old.close();
});
