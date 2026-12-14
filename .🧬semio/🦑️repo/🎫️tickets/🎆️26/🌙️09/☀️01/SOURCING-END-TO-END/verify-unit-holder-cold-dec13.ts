import assert from "node:assert/strict";
import {Database} from "bun:sqlite";
import {existsSync,mkdtempSync,mkdirSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";

const [unitModules,casModules,output] = process.argv.slice(2);
assert.ok(unitModules && casModules && output);
const root=resolve(output);
mkdirSync(root,{recursive:true});
const attempt=mkdtempSync(join(root,"case-")),store=join(attempt,"store"),cas=join(attempt,"cas"),out=join(attempt,"out");
mkdirSync(out);
process.env.SEMIO_CAS_ROOT=cas;
const {publishUnitV1,newestEntryV1}=await import(resolve(unitModules,"💾️store","🟦️.ts"));
const {readCasHoldersV1}=await import(resolve(casModules,"🫂️holders","🟦️.ts"));
const {pinCasV1,releaseCasPinsV1}=await import(resolve(casModules,"📌️pins","🟦️.ts"));
const {collectCasV1}=await import(resolve(casModules,"🧹️collector","🟦️.ts"));
const {CAS_POLICY_V1}=await import(resolve(casModules,"🧬️schema","🟦️.ts"));
const {casObjectPathV1}=await import(resolve(casModules,"🗃️store","🟦️.ts"));

const protectedKey="a".repeat(64),ordinaryKey="b".repeat(64),protectedHolder="sourcing-test-pinned";
const create=(key:string,contents:string)=>{
 const binary=join(out,"libwitness-1.rlib"),dep=join(out,"witness-1.d"),source=join(out,"lib.rs");
 writeFileSync(binary,contents);
 writeFileSync(source,"pub const VALUE:u8=1;\n");
 writeFileSync(dep,`${dep}: ${source}\n`);
 const entry=publishUnitV1(store,{key,crate:"witness",cwd:out,outDir:out,laneRoot:undefined,outputs:[binary,dep],stdout:"",stderr:"",stampDirectory:undefined});
 assert.ok(entry);
 return entry;
};
const pinned=create(protectedKey,"fixture with a pin"),ordinary=create(ordinaryKey,"fixture without a pin");
const [holder]=await readCasHoldersV1(cas,Date.now());
assert.equal(holder?.root,store);
assert.equal(holder?.pins?.queues?.[0]?.key,"localKey");
assert.equal(holder?.indexes.length,2);
await pinCasV1(cas,CAS_POLICY_V1,protectedHolder,pinned.outputs.map((entry:{sha256:string})=>entry.sha256),CAS_POLICY_V1.leaseMaxMs,Date.now());
try{
 const collection=await collectCasV1({root:cas,waitMs:5000,policy:{...CAS_POLICY_V1,capBytes:1,minimumCapBytes:1,holderProtectedShare:0,minAgeMs:0,areas:[]}});
 assert.equal(collection.status,"collected",JSON.stringify(collection));
 using db=new Database(":memory:");
 const retained=db.query<{kept:number},[number]>("SELECT CASE WHEN ?1=1 THEN 1 ELSE 0 END AS kept");
 for(const [key,pin] of [[protectedKey,1],[ordinaryKey,0]] as const)assert.equal(Number(newestEntryV1(store,key)!==undefined),retained.get(pin)?.kept);
 assert.ok(pinned.outputs.every((x:{sha256:string})=>existsSync(casObjectPathV1(cas,x.sha256))));
 assert.ok(!existsSync(casObjectPathV1(cas,ordinary.outputs[0].sha256)));
 console.log(JSON.stringify({holder:holder?.kind,registeredIndexes:holder?.indexes.length,retired:collection.holders?.evictedEntries,keptPinned:true}));
}finally{await releaseCasPinsV1(cas,protectedHolder);}
