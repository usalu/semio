/** 📌️ Contract: a reclaim of many objects reads the pin files again only when a holder changed them, and still keeps an object pinned while it runs. */
import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {createCasStoreV1} from "../../../🗃️store/🟦️.ts";
import {pinCasV1,readCasPinsV1} from "../../../📌️pins/🟦️.ts";
import {reclaimCasObjectsV1} from "../../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const scratch:string[]=[],python=testPythonV1();
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
type CaseV1={name:string;pinAfterRemovals?:number;pin?:number[];expected:{removed:number;pinned:number;reads:number}};

for(const row of vectors.cases as CaseV1[])test(row.name,async()=>{
 const root=mkdtempSync(join(tmpdir(),"reclaim-pins-"));scratch.push(root);
 const store=createCasStoreV1({root}),digests=Array.from({length:vectors.objects},(_,index)=>createHash("sha256").update("object "+index).digest("hex")),old=new Date(Date.now()-30*86400000);
 for(const digest of digests){const path=store.objectPath(digest);mkdirSync(dirname(path),{recursive:true});writeFileSync(path,"x");utimesSync(path,old,old);}
 await pinCasV1(root,store.policy,"other",[],3600000,Date.now());
 let reads=0,removals=0,pinning:Promise<void>|undefined;
 const result=await reclaimCasObjectsV1(store,digests,{held:new Map(),readPins:async(at,now)=>{reads++;return readCasPinsV1(at,now);},onReclaimed:()=>{if(++removals===row.pinAfterRemovals)pinning=pinCasV1(root,store.policy,"late",row.pin!.map(index=>digests[index]!),3600000,Date.now());}});
 await pinning;
 expect({removed:result.entries,pinned:result.pinned,reads}).toEqual(row.expected);
 for(const index of row.pin??[])expect(existsSync(store.objectPath(digests[index]!))).toBe(true);
});

test.skipIf(!python)("an independent Python model counts the same",()=>{
 const answer=Bun.spawnSync([python!,"-I",join(import.meta.dir,"🐍️.py")],{stdin:new TextEncoder().encode(JSON.stringify(vectors)),stdout:"pipe",stderr:"pipe"});
 expect(new TextDecoder().decode(answer.stderr)).toBe("");
 expect(JSON.parse(new TextDecoder().decode(answer.stdout)).results).toEqual(vectors.cases.map(row=>row.expected));
});
