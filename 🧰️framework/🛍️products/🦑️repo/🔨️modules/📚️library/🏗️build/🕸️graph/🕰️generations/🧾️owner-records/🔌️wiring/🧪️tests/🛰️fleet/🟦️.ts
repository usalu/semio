import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdtempSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createFileLeasePortV1,createGenerationStoreV1,createNodeFilePortV1} from "../../../../🟨️.mjs";
import {IDENTITY,IMPLEMENTATION,createCompute,createHolds,createMembership,ringFiles,seed} from "../../../../🧪️tests/🏃️world/🟦️.ts";
import {createFleetExchangeV1} from "../../../🛰️fleet-exchange/🟨️.mjs";
import {fleetPortOfContentV1,generationDocumentsV1} from "../../../🛰️fleet-exchange/🔌️remote/🟦️.ts";
import {createOwnerRecordsWiringV1} from "../../🟨️.mjs";

const sha=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const scratch=()=>mkdtempSync(join(realpathSync(tmpdir()),"owner-fleet-"));
const fleetStore=()=>{
 const blobs=new Map<string,Uint8Array>(),results=new Map<string,Uint8Array>();
 return{blobs,value:{
  async has(_i:string,hash:string){return blobs.has(hash);},
  async missing(_i:string,digests:any[]){return digests.filter(digest=>!blobs.has(digest.hash));},
  async read(_i:string,digest:any){return blobs.get(digest.hash);},
  async stream(){return undefined;},
  async write(_i:string,digest:any,source:Uint8Array){if(sha(source)!==digest.hash)throw Error("digest");blobs.set(digest.hash,source);},
  async readActionResult(_i:string,hash:string){return results.get(hash);},
  async writeActionResult(_i:string,hash:string,bytes:Uint8Array){results.set(hash,bytes);},
 } as any};
};
const machine=(dir:string,shared:ReturnType<typeof fleetStore>,upload:boolean)=>{
 const root=join(dir,".gen"),fs=createNodeFilePortV1(),exchange=createFleetExchangeV1({port:fleetPortOfContentV1(shared.value,"fleet"),documents:generationDocumentsV1({root,workspace:dir,fs}),platform:"p",upload});
 const wiring=createOwnerRecordsWiringV1({fs,root,implementation:IMPLEMENTATION,language:"en",write:()=>undefined,by:"test",fleet:exchange,identity:async()=>IDENTITY});
 const store=wiring.wrap(createGenerationStoreV1({root,fs,lease:createFileLeasePortV1(join(dir,".leases")),holds:createHolds(dir),resources:{facts:"repository-graph-facts:synthetic",builder:"repository-graph-build:synthetic"},onWave:wiring.onWave}));
 return{wiring,store,root,refresh:()=>({identity:IDENTITY,implementation:IMPLEMENTATION,membership:createMembership(dir),compute:createCompute(dir,[])}),closure:(roots:readonly string[])=>({identity:IDENTITY,implementation:IMPLEMENTATION,membership:createMembership(dir),compute:createCompute(dir,[]),roots,policy:"current" as const})};
};

test("a machine that planned a tree publishes its records to the fleet in the background; another machine of the same tree whose own records are gone answers a current closure from the fleet's records without planning",async()=>{
 const a=scratch(),b=scratch();
 try{
  await seed(a,ringFiles(6));await seed(b,ringFiles(6));
  const shared=fleetStore(),planner=machine(a,shared,true),small=machine(b,shared,false);
  const built=await planner.store.refresh(planner.refresh());expect(built.published).toBe(true);
  await planner.wiring.settle();expect(shared.blobs.size).toBeGreaterThan(0);
  await small.store.refresh(small.refresh());await small.wiring.settle();
  rmSync(join(small.root,"owner-records"),{recursive:true,force:true});
  const names=Object.keys(built.current.manifest!.owners).filter(name=>built.current.manifest!.owners[name].kind==="project"&&!built.current.manifest!.owners[name].tag);
  expect((await small.wiring.records.heads(names)).heads.size).toBe(0);
  const served:any=await small.store.refreshClosure(small.closure(["p0"]));
  expect(served.served).toBe("records");expect(served.built).toBe(false);expect(served.fleet.owners).toBe(served.names.size);expect(served.fleet.owners).toBeGreaterThan(0);
  expect((await small.wiring.records.heads([...served.names])).heads.size).toBe(served.names.size);
  const again:any=await small.store.refreshClosure(small.closure(["p0"]));expect(again.fleet.owners).toBe(0);
  const live=await small.wiring.liveParts(),fetched=(await small.wiring.records.heads([...served.names])).heads;
  for(const[,list]of fetched)expect(live.fragments).toContain(list[0]!.fragment);
  const before=shared.blobs.size;await small.wiring.publishTree();expect(shared.blobs.size).toBe(before);
 }finally{rmSync(a,{recursive:true,force:true});rmSync(b,{recursive:true,force:true});}
});

test("a machine without a fleet exchange writes and reads records exactly as before",async()=>{
 const dir=scratch();
 try{
  await seed(dir,ringFiles(3));
  const root=join(dir,".gen"),fs=createNodeFilePortV1(),wiring=createOwnerRecordsWiringV1({fs,root,implementation:IMPLEMENTATION,language:"de",write:()=>undefined,by:"test"});
  expect(wiring.fleet).toBeUndefined();await wiring.settle();await wiring.publishTree();
  const store=wiring.wrap(createGenerationStoreV1({root,fs,lease:createFileLeasePortV1(join(dir,".leases")),holds:createHolds(dir),resources:{facts:"repository-graph-facts:synthetic",builder:"repository-graph-build:synthetic"},onWave:wiring.onWave}));
  const built=await store.refresh({identity:IDENTITY,implementation:IMPLEMENTATION,membership:createMembership(dir),compute:createCompute(dir,[])});expect(built.published).toBe(true);
  expect((await wiring.records.heads(Object.keys(built.current.manifest!.owners))).heads.size).toBeGreaterThan(0);
 }finally{rmSync(dir,{recursive:true,force:true});}
});
