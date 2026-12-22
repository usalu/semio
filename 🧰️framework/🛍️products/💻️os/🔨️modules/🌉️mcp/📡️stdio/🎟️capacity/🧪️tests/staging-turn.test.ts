import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mcpStagingAdmissionKeyV1} from "../🟦️.ts";
import {existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import vectors from "./staging-turn.json" with {type:"json"};

const here=dirname(fileURLToPath(import.meta.url)),worker=join(here,"staging-turn-worker.ts"),owner=resolve(here,"../🟦️.ts");

test("cross-process staging admits one same-identity grant, allows other identities and cancels a waiter",async()=>{
 using db=new Database(":memory:");
 const keys=[mcpStagingAdmissionKeyV1(resolve(vectors.same.manifest),vectors.same.mode),mcpStagingAdmissionKeyV1(resolve(vectors.probe.manifest),vectors.probe.mode,"probe")];
 expect(db.query("select ?1 <> ?2 as separated").get(...keys)).toEqual({separated:1});
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"mcp-turn-")),directory=join(root,"leases"),markers=join(root,"m");
 mkdirSync(directory);mkdirSync(markers);
 for(const row of [vectors.same,vectors.other]){const path=join(root,row.manifest);mkdirSync(dirname(path),{recursive:true});writeFileSync(path,"[package]\nname = \"fixture\"\nversion = \"0.0.0\"\n");}
 const children:ReturnType<typeof Bun.spawn>[]=[];
 const start=(id:string,row:{manifest:string;mode:string;purpose?:string})=>{
  const child=Bun.spawn([process.execPath,worker,owner,directory,join(root,row.manifest),row.mode,markers,id,row.purpose??"staging"],{stdout:"pipe",stderr:"pipe"});
  children.push(child);return child;
 };
 const marker=(id:string,name:string)=>join(markers,`${id}.${name}`);
 const wait=async(id:string,name:string,child:ReturnType<typeof Bun.spawn>)=>{
  const deadline=Date.now()+vectors.deadlineMilliseconds;
  while(!existsSync(marker(id,name))){
   if(child.exitCode!==null)throw Error(`${id} exited ${child.exitCode}: ${await new Response(child.stderr).text()}`);
   if(Date.now()>deadline)throw Error(`${id} did not reach ${name}`);
   await Bun.sleep(10);
  }
 };
 const release=(id:string)=>writeFileSync(marker(id,"release"),"1");
 try{
  const first=start("first",vectors.same);await wait("first","grant",first);
  const probe=start("probe",vectors.probe);await wait("probe","grant",probe);
  const second=start("second",vectors.same);await wait("second","request",second);
  const cancelled=start("cancelled",vectors.same);await wait("cancelled","request",cancelled);
  const different=start("different",vectors.other);await wait("different","grant",different);
  const otherMode=start("mode",vectors.otherMode);await wait("mode","grant",otherMode);
  await Bun.sleep(vectors.settleMilliseconds);
  for(const id of ["second","cancelled"]){expect(existsSync(marker(id,"entered"))).toBe(false);expect(existsSync(marker(id,"grant"))).toBe(false);}
  writeFileSync(marker("cancelled","cancel"),"1");await wait("cancelled","cancelled",cancelled);
  expect(existsSync(marker("cancelled","grant"))).toBe(false);
  release("first");await wait("first","done",first);await wait("second","grant",second);
  release("second");release("different");release("mode");release("probe");
  await Promise.all(children.map(async child=>expect(await child.exited,await new Response(child.stderr).text()).toBe(0)));
  const blocker=start("blocker",vectors.same);await wait("blocker","grant",blocker);
  const nested=start("nested",vectors.same);await wait("nested","waiting",nested);
  await Bun.sleep(vectors.nestedHoldMilliseconds);
  expect(nested.exitCode,nested.exitCode===null?"":await new Response(nested.stderr).text()).toBeNull();
  release("blocker");await wait("nested","nested",nested);
  expect(await blocker.exited).toBe(0);expect(await nested.exited).toBe(0);
 }finally{
  for(const child of children)if(child.exitCode===null)child.kill();
  await Promise.all(children.map(child=>child.exited));
  rmSync(root,{recursive:true,force:true});
 }
},60000);
