/** 🏗️ Contract: room that a build needs beside the store counts as taken on the partition and never as content of the store, so an expected build output evicts nothing from a store below its own mark. */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {admitBuildDiskV1} from "../../../../🌡️host-capacity/💽️disk/🟦️.ts";
import {CAS_POLICY_V1} from "../../../🧬️schema/🟦️.ts";
import {createCasGuardV1,resetCasGuardsV1,type CasHostCollectionRequestV1} from "../../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir();mkdirSync(artifacts,{recursive:true});
const base=mkdtempSync(join(artifacts,"guard-beside-"));afterAll(()=>rmSync(base,{recursive:true,force:true}));
const policy={...CAS_POLICY_V1,highWatermark:vectors.highWatermark};
let count=0;
function guarded(row:(typeof vectors.cases)[number]){
 resetCasGuardsV1();const root=join(base,"store"+count++),asked:CasHostCollectionRequestV1[]=[];mkdirSync(join(root,"v1"),{recursive:true});
 writeFileSync(join(root,"v1","usage.json"),JSON.stringify({version:1,bytes:row.heldBytes,atMs:Date.now()-2000,measuredBytes:row.heldBytes,measuredAtMs:Date.now()-1000}));
 const partition=()=>({partition:"/v",totalBytes:row.totalBytes,freeBytes:row.freeBytes}),own={...policy,capBytes:row.capBytes};
 const guard=createCasGuardV1({root,home:join(base,"home"),policy:own,partition,usage:async()=>row.heldBytes,collect:async request=>{asked.push(request as CasHostCollectionRequestV1);return{status:"idle",partial:false,dryRun:false,scanned:0,evicted:0,freedBytes:0,busy:0,skipped:0} as never;}});
 return{root,guard,asked,partition};
}

test("the cases collect as an independent model says",async()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify(vectors),encoding:"utf8"});expect(run.stderr).toBe("");expect(JSON.parse(run.stdout)).toEqual(vectors.cases.map(row=>row.collects));
 for(const row of vectors.cases){
  const {guard,asked}=guarded(row);await guard.admit(row.incomingBytes,undefined,false,row.besideBytes);await guard.settle();
  expect([row.name,asked.length>0]).toEqual([row.name,row.collects]);
  if(asked.length>0&&row.besideBytes>1)expect([row.name,asked[0]!.incomingBytes??0,asked[0]!.partition!.freeBytes]).toEqual([row.name,0,row.freeBytes-row.besideBytes]);
 }
});

test("the admission of a build asks for room beside the store, and a refusal names the free bytes that are really there",async()=>{
 const seen:unknown[][]=[],environment={HOME:base,SEMIO_CAS_ROOT:join(base,"build"),SEMIO_HOST_RECOVERY_CHILD:"1"};
 await admitBuildDiskV1(environment,{guard:{admit:async(...row:unknown[])=>{seen.push(row);return{action:"allow"};}} as never,partition:()=>({partition:"/v",totalBytes:2**40,freeBytes:2**39}),mount:()=>"/v",workspace:base,expectedBytes:4294967296,write:()=>{},writers:[]});
 expect(seen.map(row=>[row[0],row[3]])).toEqual([[0,4294967296]]);
 const {guard}=guarded({...vectors.cases[0]!,heldBytes:1000,totalBytes:500000000000,freeBytes:5000000000,besideBytes:4900000000});
 const failure=await guard.admit(0,undefined,false,4900000000).then(()=>undefined,reason=>reason as Error);
 expect(String(failure)).toMatch(/4[.,]66/u);
});
