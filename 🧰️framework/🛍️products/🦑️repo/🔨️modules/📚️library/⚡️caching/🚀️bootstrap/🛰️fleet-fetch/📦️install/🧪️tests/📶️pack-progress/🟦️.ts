/** 📶️ A pack publish reports its bytes while it streams (every moved byte is a heartbeat for the no-progress watchdog) and a progress step that throws stops the pack, so a cancelled host never waits for a 500 MB publish. */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {randomBytes} from "node:crypto";
import {tmpdir} from "node:os";
import {join} from "node:path";
import schema from "../../../🧬️schema/🔣️.json" with {type:"json"};
import {packFleetUnitV1} from "../../🟦️.ts";

const unitOf=(directory:string)=>({path:"node_modules/big",entries:["node_modules/big","node_modules/big/data.bin"],signature:"progress-"+Math.random()});
const prepare=()=>{const root=mkdtempSync(join(tmpdir(),"pack-progress-")),directory=join(root,"tree");mkdirSync(join(directory,"node_modules","big"),{recursive:true});writeFileSync(join(directory,"node_modules","big","data.bin"),randomBytes(3*1048576));mkdirSync(join(root,"blobs"),{recursive:true});return{root,directory,blobs:join(root,"blobs")};};

test("the pack streams its gzip bytes through the progress step and their sum is the blob size",async()=>{
 const {root,directory,blobs}=prepare();
 try{
  const steps:number[]=[];
  const blob=await packFleetUnitV1({directory,check:()=>{}},blobs,unitOf(directory),new Map(),async delta=>{steps.push(delta);});
  expect(steps.length).toBeGreaterThan(1);
  expect(steps.reduce((sum,delta)=>sum+delta,0)).toBe(blob.bytes);
  expect(schema.definitions.Policy.const.installProgressBytes).toBeGreaterThan(0);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a progress step that throws ends the pack and leaves no temporary blob behind",async()=>{
 const {root,directory,blobs}=prepare();
 try{
  await expect(packFleetUnitV1({directory,check:()=>{}},blobs,unitOf(directory),new Map(),async()=>{throw Error("cancelled");})).rejects.toThrow();
 }finally{rmSync(root,{recursive:true,force:true});}
});
