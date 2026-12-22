import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdir,mkdtemp,rm,writeFile,symlink,chmod,readFile} from "node:fs/promises";
import {writeFileSync,chmodSync,lstatSync,constants} from "node:fs";
import {join,dirname,resolve} from "node:path";
import {tmpdir} from "node:os";
import {createHash} from "node:crypto";

test("held dependency gates settle before the child starts",async()=>{
 const text=await Bun.file(new URL("../🟦️.ts",import.meta.url)).text(),start=text.indexOf("async function launchHeldRuntimeBoundCloneV1"),a=text.indexOf(" const [{withShortLandSourceOverlayV1}",start),b=text.indexOf("\n ]);",a);expect(start).toBeGreaterThanOrEqual(0);expect(a).toBeGreaterThan(start);expect(b).toBeGreaterThan(a);
 const injected=" const {withShortLandSourceOverlayV1,materializePlaygroundSourceOverlayV1,withJavascriptDependencyCaptureBindingsV1,inspectMaterializationSourcesV1,selectMaterializationSourcesV1}=globalThis.__dependencyLifetimePorts;";
 let body=text.slice(start,a)+injected+text.slice(b+5);body=body.replace("async function launchHeldRuntimeBoundCloneV1","export async function launchHeldRuntimeBoundCloneV1");
 const prefix="const {requireCheckoutSnapshotRootV1,checkResourceLeaseControl,requireMaterializedBindingTargetsV1,withMaterializedRemovalV1,writeFileSync,chmodSync,lstatSync,join,dirname,createHash,withOwnedResidentCommandChannelV1,readOwnedCommandChannelLineV1,validateJsonSchemaSubset,streamOwnedCommandChannelV1,writeOwnedCommandChannelV1,schema,materializationSchema,protocol}=globalThis.__dependencyLifetimePorts;";
 const code=new Bun.Transpiler({loader:"ts"}).transformSync(prefix+body),base=await mkdtemp(join(tmpdir(),"dependency-life-")),root=join(base,"w"),db=new Database(":memory:");
 db.run("create table events(n integer primary key autoincrement,name text)");const event=(name:string)=>db.run("insert into events(name) values(?)",[name]);let held=false;
 (globalThis as any).__dependencyLifetimePorts={
  requireCheckoutSnapshotRootV1:async()=>({digest:"a".repeat(64),bytes:0,files:0}),checkResourceLeaseControl:()=>{},requireMaterializedBindingTargetsV1:()=>{},withMaterializedRemovalV1:async(_d:unknown,run:()=>Promise<unknown>)=>run(),
  writeFileSync,chmodSync,lstatSync,join,dirname,createHash,schema:{$defs:{Hello:{},Frame:{}}},materializationSchema:{$defs:{Receipt:{}}},protocol:{childFlag:"--held"},validateJsonSchemaSubset:()=>[],
  withJavascriptDependencyCaptureBindingsV1:async(_w:unknown,_i:unknown,_c:unknown,run:(bindings:Map<string,string>,control:object,generations:Map<string,object>,providers:object)=>Promise<unknown>)=>{if(held)throw Error("nested gate");held=true;event("capture-enter");try{return await run(new Map(),{},new Map(),{});}finally{held=false;event("capture-exit");}},
  inspectMaterializationSourcesV1:async()=>[],selectMaterializationSourcesV1:async()=>new Map(),
  withShortLandSourceOverlayV1:async(_w:unknown,_s:unknown,_e:unknown,_c:unknown,run:(root:string,placement:{mode:string})=>Promise<unknown>)=>{if(held)throw Error("gate held at admission");event("overlay-enter");await mkdir(root);try{return await run(root,{mode:"full"});}finally{event("overlay-exit");}},
  materializePlaygroundSourceOverlayV1:async()=>{await mkdir(join(base,"d"));return {generations:[]};},
  withOwnedResidentCommandChannelV1:async(_exe:unknown,_args:unknown,_cwd:unknown,_opts:unknown,run:(channel:{pid:number})=>Promise<void>)=>{if(held)throw Error("gate held at child start");event("child-start");await run({pid:77});return {value:{status:0}};},
  readOwnedCommandChannelLineV1:async()=>JSON.stringify({pid:77,nonce:"x"}),streamOwnedCommandChannelV1:async()=>{},
  writeOwnedCommandChannelV1:async(_channel:unknown,message:{text:string})=>{const frame=JSON.parse(message.text);expect(frame.bindingDigest).toMatch(/^[a-f0-9]{64}$/u);expect(frame.dependencyReceiptSha256).toMatch(/^[a-f0-9]{64}$/u);event("frame");},
 };
 try{
  const owner=await import("data:text/javascript;base64,"+Buffer.from(code).toString("base64"));await owner.launchHeldRuntimeBoundCloneV1({}, {}, {origin:"/origin",executionRoot:"/held",runtimeDigest:"a".repeat(64)},[],{}, {},()=>{});
  const result=db.query("select group_concat(name,',') as value from events").get() as {value:string};expect(result.value).toBe("capture-enter,capture-exit,overlay-enter,capture-enter,capture-exit,child-start,frame,overlay-exit");
 }finally{delete (globalThis as any).__dependencyLifetimePorts;db.close();await rm(base,{recursive:true,force:true});}
});

test("private readonly directories settle without touching symlink targets",async()=>{
 const text=await Bun.file(new URL("../🟦️.ts",import.meta.url)).text(),start=text.indexOf("async function prepareMaterializedRemovalV1"),end=text.indexOf("/** 🚀️ Launches the bound clone",start);expect(start).toBeGreaterThanOrEqual(0);expect(end).toBeGreaterThan(start);
 const source='import {constants} from "node:fs";import {resolve,join} from "node:path";'+text.slice(start,end).replace("async function withMaterializedRemovalV1","export async function withMaterializedRemovalV1"),code=new Bun.Transpiler({loader:"ts"}).transformSync(source),owner=await import("data:text/javascript;base64,"+Buffer.from(code).toString("base64")),base=await mkdtemp(join(tmpdir(),"dependency-cleanup-")),root=join(base,"d"),target=join(base,"outside");
 try{
  await mkdir(join(root,"nested"),{recursive:true});await mkdir(target);await writeFile(join(target,"keep"),"keep");await writeFile(join(root,"nested","x"),"x");await symlink(target,join(root,"nested","link"),"junction");if(process.platform!=="win32")await chmod(join(root,"nested"),0o555);
  const marker=Error("consumer failed");await expect(owner.withMaterializedRemovalV1(root,async()=>{throw marker;})).rejects.toBe(marker);await rm(root,{recursive:true});expect(await readFile(join(target,"keep"),"utf8")).toBe("keep");
 }finally{await chmod(join(root,"nested"),0o755).catch(()=>{});await rm(base,{recursive:true,force:true});}
});
