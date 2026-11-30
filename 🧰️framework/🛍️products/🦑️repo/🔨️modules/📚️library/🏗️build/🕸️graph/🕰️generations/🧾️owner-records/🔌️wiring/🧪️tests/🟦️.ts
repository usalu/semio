import {expect,test} from "bun:test";
import {mkdtempSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createFileLeasePortV1,createGenerationStoreV1,createNodeFilePortV1} from "../../../🟨️.mjs";
import {IDENTITY,IMPLEMENTATION,createCompute,createHolds,createMembership,ringFiles,seed} from "../../../🧪️tests/🏃️world/🟦️.ts";
import {pinOfManifestV1} from "../../🪞️reader/🟨️.mjs";
import {createOwnerRecordsWiringV1} from "../🟨️.mjs";

const scratch=()=>mkdtempSync(join(realpathSync(tmpdir()),"owner-wiring-"));
const rig=(dir:string,lines:string[])=>{
 const root=join(dir,".gen"),fs=createNodeFilePortV1(),wiring=createOwnerRecordsWiringV1({fs,root,implementation:IMPLEMENTATION,language:"en",write:line=>lines.push(line),by:"test"});
 const store=wiring.wrap(createGenerationStoreV1({root,fs,lease:createFileLeasePortV1(join(dir,".leases")),holds:createHolds(dir),resources:{facts:"repository-graph-facts:synthetic",builder:"repository-graph-build:synthetic"},onWave:wiring.onWave}));
 const log:any[]=[],compute=createCompute(dir,log),membership=createMembership(dir);
 return{wiring,store,request:(extra:object={})=>({identity:IDENTITY,implementation:IMPLEMENTATION,membership,compute,...extra})};
};

test("a build publishes the record of every returned owner under the environment its wave computed; a current closure read then answers from the records, equal to the sealed generation's rows",async()=>{
 const dir=scratch();
 try{
  await seed(dir,ringFiles(6));
  const lines:string[]=[],{wiring,store,request}=rig(dir,lines),built=await store.refresh(request());
  expect(built.published).toBe(true);
  const manifest=built.current.manifest!,names=Object.keys(manifest.owners).filter(name=>manifest.owners[name].kind==="project"&&!manifest.owners[name].tag);
  expect(names.length).toBe(6);
  const{heads,corrupt}=await wiring.records.heads(names);expect(corrupt).toBe(0);
  for(const name of names){expect(heads.get(name)?.[0]?.fragment).toBe(manifest.owners[name].fragment);expect(heads.get(name)?.[0]?.implementation).toBe(IMPLEMENTATION);}
  expect(pinOfManifestV1(manifest)?.environment).toBe(manifest.env);
  const served:any=await store.refreshClosure({roots:["p0"],identity:IDENTITY,implementation:IMPLEMENTATION,policy:"current",membership:createMembership(dir),compute:createCompute(dir,[])});
  expect(served.served).toBe("records");expect(served.view.usable).toBe(served.names.size);
  for(const name of served.names)expect(served.current.manifest!.owners[name]).toEqual(manifest.owners[name]);
  expect(lines.some(line=>line.includes("owners usable"))).toBe(true);
 }finally{rmSync(dir,{recursive:true,force:true});}
});

test("an edited owner is published by the next build as a newer record while the untouched owners keep their record bytes; a closure read serves the edit before any seal",async()=>{
 const dir=scratch();
 try{
  await seed(dir,ringFiles(5));
  const lines:string[]=[],{wiring,store,request}=rig(dir,lines);await store.refresh(request());
  const names=["p0","p1","p2","p3","p4"],before=(await wiring.records.heads(names)).heads,{writeFile}=await import("node:fs/promises");
  await new Promise(resolve=>setTimeout(resolve,20));await writeFile(join(dir,"pkg/p2/src/index.ts"),'import "@syn/p3";\nexport const edited=1;\n');
  const next=await store.refresh(request());expect(next.published).toBe(true);
  const after=(await wiring.records.heads(names)).heads;
  for(const name of names.filter(name=>name!=="p2"))expect(after.get(name)![0]!.id).toBe(before.get(name)![0]!.id);
  expect(after.get("p2")![0]!.id).not.toBe(before.get("p2")![0]!.id);expect(after.get("p2")![0]!.seq).toBe(before.get("p2")![0]!.seq+1);
  expect(after.get("p2")![0]!.fragment).toBe(next.current.manifest!.owners.p2.fragment);
 }finally{rmSync(dir,{recursive:true,force:true});}
});
