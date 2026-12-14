import {expect,test} from "bun:test";
import {dirname,join} from "node:path";
import {loadProductFunctionsSyncV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts";
import {UnitEvictionEvidenceV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🫂️holders/eviction.ts";

test("collector reports only successfully removed unit keys",async()=>{
 const root="/fixture",keys=["a".repeat(64),"b".repeat(64),"c".repeat(64)],files=keys.map(k=>join(root,"e",k.slice(0,2),k,"000000000000001-aaaaaa.json"));
 const holder={version:1,holder:"one",kind:"unit-cache",root,renewedAtMs:1,expiresAtMs:2,indexes:[{directory:join(root,"e"),references:[]}],evictionLog:join(root,"y","evictions.jsonl")};
 const held={holders:[holder],entries:files.map(file=>({file,holder:"one",digests:[]})),digests:new Map()},records:any[]=[];
 const {evictHolders}=loadProductFunctionsSyncV1(new URL("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🧹️collector/🟦️.ts",import.meta.url),["evictHolders"],{
  heldOnDisk:async()=>new Map(),holderSummary:()=>({}),planCasHolderEvictionV1:()=>({entries:files,digests:[],protectedEntries:0}),
  unlink:async(file:string)=>{if(file===files[1])throw Object.assign(new Error("missing"),{code:"ENOENT"});if(file===files[2])throw Object.assign(new Error("denied"),{code:"EACCES"});},
  rmdir:async()=>{},dirname,join,UnitEvictionEvidenceV1,readCasHeldV1:async()=>held,reclaimCasObjectsV1:async()=>({entries:0,bytes:0}),recordCasHolderEvictionV1:async(...args:any[])=>{records.push(args);}
 });
 await evictHolders({root:"/cas",role:"collector"},{holderProtectedShare:0,heldCapBytes:1,fanOutHexLength:2},held,new Map(),1,()=>1);
 expect(records).toHaveLength(1);expect(records[0][1].unitKeys).toEqual([keys[0]]);expect(records[0][1].omittedUnitKeys).toBe(0);
});

test("eviction schema accepts bounded distinct keys and rejects overflow",async()=>{
 const {default:Ajv}=await import("ajv");
 const schema=await Bun.file(join(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧬️schema/🔣️.json")).json();
 const valid=new Ajv({strict:true}).compile(schema.definitions.Eviction),row={version:1,atMs:1,pid:1,capacity:1,capacityBytes:2,reason:"capacity",unitKeys:["a".repeat(64)],omittedUnitKeys:0};
 expect(valid(row)).toBe(true);expect(valid({...row,unitKeys:Array.from({length:65},(_,i)=>i.toString(16).padStart(64,"0"))})).toBe(false);expect(valid({...row,unitKeys:["x".repeat(64)]})).toBe(false);
});
