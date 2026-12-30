import {afterAll,expect,test} from "bun:test";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {CAS_POLICY_V1} from "../../../🗄️cas/🧬️schema/🟦️.ts";
import {createCasStoreV1} from "../../../🗄️cas/🗃️store/🟦️.ts";
import {casReserveBytesV1} from "../../../🗄️cas/🌡️partition/🟦️.ts";
import {casUsageHintPathV1,recordCasMeasurementV1,writeCasCensusV1,type CasCensusV1} from "../../../🗄️cas/🧹️collector/🟦️.ts";
import {CasCapRefusalV1} from "../../../🗄️cas/🚦️guard/🟦️.ts";
import {readCasPinsV1} from "../../../🗄️cas/📌️pins/🟦️.ts";
import {slotIdV1} from "../../../🪢️slots/🟦️.ts";
import {planRemoteCacheBlobBoundV1} from "../../🧹️collector/🟦️.ts";
import {remoteCacheBlobBoundV1} from "../../🖥️server/🟦️.ts";
import {RemoteCacheStoreV1} from "../../💾️store/🟦️.ts";
import {declareV1,openTreeDigestsV1} from "../../🏷️retention/🍂️staleness/🟦️.ts";

const python=testPythonV1(),scratch:string[]=[];
const directory=(label:string)=>{const path=mkdtempSync(join(tmpdir(),`rcache-blob-${label}-`));scratch.push(path);return path;};
const sha=(value:Uint8Array|string)=>createHash("sha256").update(value).digest("hex");
const sleep=(milliseconds:number)=>new Promise<void>(done=>setTimeout(done,milliseconds));
const body=(bytes:Uint8Array)=>(async function*(){yield bytes;})();
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
function seeded(seed:number):()=>number{return ()=>{seed=(seed+0x6d2b79f5)|0;let value=Math.imul(seed^(seed>>>15),1|seed);value^=value+Math.imul(value^(value>>>7),61|value);return ((value^(value>>>14))>>>0)/4294967296;};}

const oracle=`
import json,sys
out=[]
for request in json.load(sys.stdin):
    rows=request["rows"];sizes=request["sizes"];bound=request["bound"]
    holders={}
    for row in rows:
        for h in set(row["refs"]):holders[h]=holders.get(h,0)+1
    before=sum(sizes[h] for h in holders)
    if before<=bound:
        out.append({"before":before,"after":before,"keys":[]});continue
    target=bound*9//10;after=before;keys=[]
    order=sorted([r for r in rows if not r["guarded"] and r["refs"]],key=lambda r:(r["tier"],r["accessed"],r["key"]))
    for row in order:
        if after<=target:break
        for h in set(row["refs"]):
            holders[h]-=1
            if holders[h]==0:after-=sizes[h]
        keys.append(row["key"])
    out.append({"before":before,"after":after,"keys":keys})
print(json.dumps(out))
`;

test.skipIf(!python)("the blob bound plan equals an independent Python model on 300 seeded stores with shared blobs, tiers, guards and ties",()=>{
 const next=seeded(20261123),requests:{rows:{key:string;accessed:number;tier:number;refs:string[];guarded:boolean}[];sizes:Record<string,number>;bound:number}[]=[];
 for(let round=0;round<300;round++){
  const blobs=Array.from({length:1+Math.floor(next()*25)},(_,index)=>`b${index}`),sizes=Object.fromEntries(blobs.map(blob=>[blob,1+Math.floor(next()*900)])),rows=[];
  for(let index=0;index<Math.floor(next()*40);index++)rows.push({key:`main/nx/${String(index).padStart(2,"0")}/k${index}`,accessed:Math.floor(next()*(round%3===0?4:500)),tier:Math.floor(next()*3),refs:Array.from({length:Math.floor(next()*4)},()=>blobs[Math.floor(next()*blobs.length)]!),guarded:next()<0.1});
  const total=Object.values(sizes).reduce((sum,size)=>sum+size,0);
  requests.push({rows,sizes,bound:Math.max(1,Math.floor(total*(0.2+next()*1.1)))});
 }
 const result=Bun.spawnSync([python!,"-I","-c",oracle],{stdin:new TextEncoder().encode(JSON.stringify(requests)),stdout:"pipe",stderr:"pipe"});
 expect(result.exitCode,result.stderr.toString()).toBe(0);
 const model=JSON.parse(result.stdout.toString()) as {before:number;after:number;keys:string[]}[];let evicting=0;
 requests.forEach((request,index)=>{
  const ours=planRemoteCacheBlobBoundV1(request.rows,hash=>request.sizes[hash]!,request.bound);
  expect({before:ours.before,after:ours.after,keys:[...ours.keys]},`round ${index}`).toEqual(model[index]!);
  if(ours.keys.length>0)evicting++;
  for(const key of ours.keys)expect(request.rows.find(row=>row.key===key)!.guarded,"a guarded entry is never taken").toBe(false);
 });
 expect(evicting).toBeGreaterThan(100);
});

test("the server bound is a share of the host store's cap in force and follows the cap",async()=>{
 const root=directory("cap"),small={root,policy:{...CAS_POLICY_V1,capBytes:2**30}},large={root,policy:{...CAS_POLICY_V1,capBytes:2**31}},none=()=>undefined;
 expect(await remoteCacheBlobBoundV1(small,50,none)).toBe(2**29);
 expect(await remoteCacheBlobBoundV1(large,50,none)).toBe(2**30);
 expect(await remoteCacheBlobBoundV1(large,25,none)).toBe(2**29);
 expect(await remoteCacheBlobBoundV1(large,undefined,none)).toBeUndefined();
 const full=()=>({partition:"/volume",totalBytes:926*2**30,freeBytes:2**30,role:"cache-host" as const});
 expect(await remoteCacheBlobBoundV1(large,50,full),"a partition far below its hard reserve leaves no bound at all").toBe(0);
});

test("the server bound shrinks as the free space nears the hard reserve and is judged on the newest measurement, not on the last collection",async()=>{
 const root=directory("free"),host={root,policy:CAS_POLICY_V1},total=926*2**30,reserve=casReserveBytesV1(CAS_POLICY_V1,{totalBytes:total,role:"cache-host"}),at=(free:number)=>()=>({partition:"/volume",totalBytes:total,freeBytes:free,role:"cache-host" as const});
 mkdirSync(join(root,"v1"),{recursive:true});writeFileSync(casUsageHintPathV1(root),JSON.stringify({version:1,bytes:60*2**30,atMs:Date.now()-3600000}));
 const stale=await remoteCacheBlobBoundV1(host,50,at(reserve+20*2**30));
 expect(await recordCasMeasurementV1(root,100*2**30,Date.now())).toBe(true);
 const fresh=await remoteCacheBlobBoundV1(host,50,at(reserve+20*2**30)),tight=await remoteCacheBlobBoundV1(host,50,at(reserve+2*2**30)),roomy=await remoteCacheBlobBoundV1(host,50,at(reserve+80*2**30));
 expect(fresh,"more stored than the cap allows is pressure, which lowers the bound").toBeLessThanOrEqual(stale!);
 expect(tight).toBeLessThan(fresh!);
 expect(tight).toBeLessThanOrEqual(Math.floor((100*2**30+2*2**30)/2));
 expect(roomy).toBeGreaterThan(fresh!);
 const upload={capBytes:0,reserveBytes:3*2**30};
 expect(await remoteCacheBlobBoundV1(host,50,at(reserve+2*2**30),undefined,undefined,upload),"the pressure of the stored bytes is already larger than what the upload lacks").toBe(tight);
 const unmeasured={root:directory("upload"),policy:CAS_POLICY_V1},open=await remoteCacheBlobBoundV1(unmeasured,50,at(reserve+2*2**30));
 expect(await remoteCacheBlobBoundV1(unmeasured,50,at(reserve+2*2**30),undefined,undefined,upload)).toBe(open!-2**30);
 expect(await remoteCacheBlobBoundV1(host,50,at(reserve+80*2**30),undefined,undefined,upload)).toBe(roomy);
});

const censusOf=(held:number,atMs:number):CasCensusV1=>({version:1,atMs,objects:1,bytes:held,classes:{pinned:{objects:0,bytes:0},held:{objects:1,bytes:held},leased:{objects:0,bytes:0},linked:{objects:0,bytes:0},expired:{objects:0,bytes:0},young:{objects:0,bytes:0},unreferenced:{objects:0,bytes:0}},holders:[]});

test("the server bound leaves room for what the unit caches hold: the share while they hold little, less as they hold more, never below the floor, and the share alone for a census that is missing or too old",async()=>{
 const root=directory("room"),host={root,policy:{...CAS_POLICY_V1,capBytes:100*2**30}},room={headroomPercent:10,floorPercent:5,censusMaximumSeconds:3600},none=()=>undefined,GiB=2**30;
 mkdirSync(join(root,"v1"),{recursive:true});
 expect(await remoteCacheBlobBoundV1(host,50,none,room),"no census: the share alone").toBe(50*GiB);
 await writeCasCensusV1(root,censusOf(20*GiB,Date.now()));
 expect(await remoteCacheBlobBoundV1(host,50,none,room),"little held: the share").toBe(50*GiB);
 await writeCasCensusV1(root,censusOf(60*GiB,Date.now()));
 expect(await remoteCacheBlobBoundV1(host,50,none,room),"cap - held - headroom").toBe(30*GiB);
 await writeCasCensusV1(root,censusOf(99*GiB,Date.now()));
 expect(await remoteCacheBlobBoundV1(host,50,none,room),"the floor").toBe(5*GiB);
 await writeCasCensusV1(root,censusOf(60*GiB,Date.now()-7200000));
 expect(await remoteCacheBlobBoundV1(host,50,none,room),"a census older than the maximum is not believed").toBe(50*GiB);
 await writeCasCensusV1(root,censusOf(60*GiB,Date.now()));
 expect(await remoteCacheBlobBoundV1(host,50,none),"without room the share alone").toBe(50*GiB);
 const python3=python;
 if(python3){
  const model=Bun.spawnSync([python3,"-I","-c","import json,sys\nr=json.load(sys.stdin)\nprint(min(r['share'],max(r['cap']*r['floor']//100,r['cap']-r['held']-r['cap']*r['headroom']//100)))"],{stdin:new TextEncoder().encode(JSON.stringify({share:50*GiB,cap:100*GiB,held:60*GiB,floor:5,headroom:10})),stdout:"pipe"});
  expect(Number(model.stdout.toString().trim())).toBe(30*GiB);
 }
});

test("the server bound counts what the fleet uploads and no pin holds yet (young) as headroom when that is more than the percentage, and what a sweep can take at once never",async()=>{
 const root=directory("transient"),GiB=2**30,host={root,policy:{...CAS_POLICY_V1,capBytes:100*GiB}},room={headroomPercent:8,floorPercent:5,censusMaximumSeconds:3600},none=()=>undefined,base=censusOf(0,Date.now());
 mkdirSync(join(root,"v1"),{recursive:true});
 const withClasses=(young:number,unreferenced:number,expired:number):CasCensusV1=>({...base,classes:{...base.classes,pinned:{objects:1,bytes:60*GiB},young:{objects:1,bytes:young},unreferenced:{objects:1,bytes:unreferenced},expired:{objects:1,bytes:expired}},holders:[{kind:"pin",holder:"remote-cache-live-1",label:"remote-cache-live-1",entries:0,objects:1,bytes:60*GiB}]});
 await writeCasCensusV1(root,withClasses(2*GiB,GiB,0));
 expect(await remoteCacheBlobBoundV1(host,95,none,room),"transient below the percentage: the percentage").toBe(92*GiB);
 await writeCasCensusV1(root,withClasses(10*GiB,4*GiB,2*GiB));
 expect(await remoteCacheBlobBoundV1(host,95,none,room),"young above the percentage: the young bytes").toBe(90*GiB);
 await writeCasCensusV1(root,withClasses(2*GiB,30*GiB,9*GiB));
 expect(await remoteCacheBlobBoundV1(host,95,none,room),"unreferenced and expired bytes need no headroom").toBe(92*GiB);
});

test("the bound does not chase its own releases: unreferenced content of a switch lowers it by nothing, and what the server lets go becomes unreferenced and never lowers the next bound (29 December, 08:21: 16.6 GiB fell to 8.8)",async()=>{
 const root=directory("chase"),GiB=2**30,host={root,policy:{...CAS_POLICY_V1,capBytes:Math.round(30.5*GiB)}},room={headroomPercent:25,floorPercent:5,censusMaximumSeconds:21600},none=()=>undefined;
 mkdirSync(join(root,"v1"),{recursive:true});let own=16.6*GiB,released=13.3*GiB;const bounds:number[]=[];
 for(let pass=0;pass<8;pass++){
  const base=censusOf(Math.round(6.2*GiB),Date.now());
  await writeCasCensusV1(root,{...base,classes:{...base.classes,pinned:{objects:1,bytes:Math.round(own)},unreferenced:{objects:1,bytes:Math.round(released)}},holders:[{kind:"pin",holder:"remote-cache-live-1",label:"remote-cache-live-1",entries:0,objects:1,bytes:Math.round(own)}]});
  const bound=(await remoteCacheBlobBoundV1(host,50,none,room))!;bounds.push(bound);
  if(own>bound){released+=own-bound*0.9;own=bound*0.9;}
 }
 expect(new Set(bounds).size,bounds.map(bound=>(bound/GiB).toFixed(1)).join(" ")).toBe(1);
 expect(own).toBeGreaterThan(13*GiB);
});

test("a write the host store refuses at its cap makes room at once: the collection that the admitted-bytes trigger would only start later runs now, so the retry of the upload meets the room",async()=>{
 const tree=directory("relief-tree"),folder=directory("relief-store"),cas=directory("relief-cas"),inner=createCasStoreV1({root:cas,policy:{...CAS_POLICY_V1,minAgeMs:0}}),refuse={value:false},bound={value:undefined as number|undefined};
 const original=inner.putChecked.bind(inner),host={...inner,putChecked:(async(...rest:Parameters<typeof inner.putChecked>)=>{if(refuse.value)throw new CasCapRefusalV1(10,5);return original(...rest);}) as typeof inner.putChecked};
 writeFileSync(join(tree,"a.rs"),"a v1");
 const store=await RemoteCacheStoreV1.open({directory:folder,host,maximumBytes:2**30,maximumEntryBytes:2**22,maximumAgeMilliseconds:0,graceMilliseconds:60,blobBoundBytes:()=>bound.value,staleness:{mode:"enforce",tree:await openTreeDigestsV1(tree),examples:5,recheckMilliseconds:0,manifestNames:["unit.json"]}});
 const put=async(key:string,size:number)=>{const bytes=bytesOf(key,size);return store.put("main","nx",key,body(bytes),{mode:"keep",declaredLength:bytes.length});};
 expect(await put("old1",BLOCK)).toBe("created");expect(await put("old2",BLOCK)).toBe("created");
 await sleep(150);bound.value=1.2*BLOCK;refuse.value=true;
 expect(await put("new",BLOCK),"the refused write is answered as before").toBe("capacity");
 let live=true;for(let waited=0;live&&waited<3000;waited+=50){await sleep(50);live=(await store.read("main","nx","old1"))!==undefined;}
 expect(live,"the collection that follows the refusal took the oldest entry over the bound").toBe(false);
 await store.close();
});

const BLOCK=4096;
const bytesOf=(name:string,size:number)=>new TextEncoder().encode(name.repeat(Math.ceil(size/name.length)).slice(0,size));
async function fixture(mode:"dry-run"|"enforce",bound:{value:number|undefined}){
 const tree=directory("tree"),folder=directory("store"),cas=directory("cas"),host=createCasStoreV1({root:cas,policy:{...CAS_POLICY_V1,minAgeMs:0,partition:{lowUsedFraction:0.98,highUsedFraction:0.99,criticalUsedFraction:0.999}}});
 writeFileSync(join(tree,"a.rs"),"a v1");
 const store=await RemoteCacheStoreV1.open({directory:folder,host,maximumBytes:2**30,maximumEntryBytes:2**22,maximumAgeMilliseconds:0,graceMilliseconds:60,blobBoundBytes:()=>bound.value,staleness:{mode,tree:await openTreeDigestsV1(tree),examples:5,recheckMilliseconds:0,manifestNames:["unit.json"]}});
 const declared=(name:string,source:string)=>({slot:slotIdV1("rust-unit",[name,"build","",""]),declaration:declareV1({kind:"rust-unit",toolchain:sha("t1"),sources:[{path:"a.rs",sha256:sha(source)}],externs:[]})});
 const put=async(key:string,size:number,slot?:ReturnType<typeof declared>)=>{const bytes=bytesOf(key,size);await store.put("main","nx",key,body(bytes),{mode:"keep",declaredLength:bytes.length,...slot===undefined?{}:{slot}});await sleep(3);return sha(bytes);};
 return {store,host,cas,declared,put,live:async(key:string)=>(await store.read("main","nx",key))!==undefined};
}

for(const mode of ["dry-run","enforce"] as const)test(`${mode}: over the bound the store evicts undeclared entries oldest first, then declared ones, unpins their blobs and accepts the next write`,async()=>{
 const bound={value:undefined as number|undefined},{store,host,cas,declared,put,live}=await fixture(mode,bound);
 const hashes:Record<string,string>={};
 for(const key of ["u1","u2","u3"])hashes[key]=await put(key,BLOCK);
 for(const key of ["d1","d2"])hashes[key]=await put(key,BLOCK,declared(key,"a v1"));
 await sleep(120);
 await store.collect();expect(store.usage().blobs.boundBytes,"no bound, nothing evicted").toBeNull();
 for(const key of ["u1","u2","u3","d1","d2"])expect(await live(key)).toBe(true);
 const pinnedBefore=await store.pinLive();expect(pinnedBefore).toBe(2);
 bound.value=4.5*BLOCK;await store.collect();
 expect(store.usage().blobs).toMatchObject({boundBytes:4.5*BLOCK});
 expect(await live("u1"),"the oldest undeclared entry went first").toBe(false);expect(await live("u2"),"down to nine tenths of the bound only").toBe(true);
 expect(await live("u3")).toBe(true);expect(await live("d1")).toBe(true);expect(await live("d2")).toBe(true);
 expect(existsSync(host.objectPath(hashes.u1!)),"its blob left the host store").toBe(false);
 expect(store.usage().blobs.referencedBytes!).toBeLessThanOrEqual(4.05*BLOCK);
 bound.value=1.5*BLOCK;await store.collect();
 expect(await live("u2")).toBe(false);expect(await live("u3")).toBe(false);expect(await live("d1"),"declared entries go after the undeclared ones, least recently used first").toBe(false);expect(await live("d2")).toBe(true);
 expect(await store.pinLive(),"the pinned set shrinks with the evicted entries").toBe(1);
 expect([...(await readCasPinsV1(cas,Date.now())).keys()]).toEqual([hashes.d2!]);
 expect(await put("fresh",BLOCK),"the next write is accepted").toBe(sha(bytesOf("fresh",BLOCK)));
 expect(await live("fresh")).toBe(true);
 expect(store.usage().blobs.evictedBytes).toBeGreaterThanOrEqual(4*BLOCK);expect(store.usage().blobs.referencedBytes!).toBeLessThanOrEqual(1.35*BLOCK);
 await store.close();
});
