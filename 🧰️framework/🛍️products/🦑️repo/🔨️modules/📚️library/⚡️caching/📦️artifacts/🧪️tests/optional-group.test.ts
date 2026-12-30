import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {mkdtempSync,writeFileSync,rmSync,readFileSync} from "node:fs";
import {join} from "node:path";
import {withRepositoryArtifactGroupV1,withOptionalRepositoryArtifactGroupV1,withRepositoryArtifactGroupTaskV1} from "../👓️reading/📚️group/🟦️.ts";
import {stageRepositoryArtifacts,withRepositoryArtifactDestinationV1} from "../🟦️.ts";
import {withRepositoryCacheStoreV1} from "../../💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts";
import {createIssuedResourceControlV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {privateRepositoryWorkspaceV1} from "../../../🧪️testing/🧫️private-repository/🟦️.ts";
import fixture from "./optional-group.json" with {type:"json"};
import requestSchema from "../👓️reading/🧬️schema/🔣️.json" with {type:"json"};
const repository=await privateRepositoryWorkspaceV1();
await repository.prepare("leases","products");
test("optional leased miss permits publication and strict reader still refuses absence",async()=>{
 const invoke=(body:Parameters<typeof repository.invoke>[0])=>repository.invoke(body,{maximumElapsedMilliseconds:110000});
 await invoke(original=>withRepositoryCacheStoreV1(repository.root,"products",original,createIssuedResourceControlV1(original,"test:optional",0),async(store,phase)=>{
  const root=mkdtempSync(join(store.root,"opt-")),path=join(root,"package"),source=join(root,"source"),request={...fixture.request,version:1 as const,path},db=new Database(":memory:");
  try{
   expect(new Ajv({strict:true}).validate(requestSchema,request)).toBe(true);
   const options={workspace:repository.root,invocation:original,storage:store.storage,control:store.control,phaseControl:phase,requests:[request]};
   let entered=false;
   const missing=await withOptionalRepositoryArtifactGroupV1(options,async()=>{entered=true;return true;});
   expect(missing).toBeUndefined();
   expect(entered).toBe(false);
   writeFileSync(source,"fixture");
   await withRepositoryArtifactDestinationV1({workspace:repository.root,invocation:original,storage:store.storage,control:store.control,phaseControl:phase,directory:path},destination=>stageRepositoryArtifacts(destination,request.owner,new Map([["value",source]])));
   const value=await withOptionalRepositoryArtifactGroupV1(options,reader=>withRepositoryArtifactGroupTaskV1(reader,original,async group=>readFileSync(join(group.artifacts[0]!.path,"value"),"utf8")));
   db.exec("create table observed(step integer primary key, value text)");
   db.query("insert into observed values(?,?)").run(0,missing??null);db.query("insert into observed values(?,?)").run(1,(value??null) as string|null);
   expect((db.query("select value from observed order by step").all() as {value:string|null}[]).map(row=>row.value)).toEqual(fixture.expected);
  }finally{db.close();rmSync(root,{recursive:true,force:true});}
 }));
 let strict:unknown;
 try{await invoke(original=>withRepositoryCacheStoreV1(repository.root,"products",original,createIssuedResourceControlV1(original,"test:strict",0),async(store,phase)=>{const path=join(store.root,"strict-missing"),request={...fixture.request,version:1 as const,path};await withRepositoryArtifactGroupV1({workspace:repository.root,invocation:original,storage:store.storage,control:store.control,phaseControl:phase,requests:[request]},async()=>true);}));}catch(error){strict=error;}
 expect(String(strict)).toMatch(/ENOENT|no such file/u);
},120000);

test("retained WASM reads use the optional group and malformed roots remain errors",async()=>{
 const source=readFileSync(join(import.meta.dir,"../🕸️wasm/👓️reading/🟦️.ts"),"utf8");
 expect(source).toContain("withOptionalRepositoryArtifactGroupV1");
 expect(source).toContain("root,consume,true");
 let failure:unknown;
 try{await repository.invoke(original=>withRepositoryCacheStoreV1(repository.root,"products",original,createIssuedResourceControlV1(original,"test:malformed",0),async(store,phase)=>{const path=join(store.root,"malformed-package");writeFileSync(path,"not a directory");const request={...fixture.request,version:1 as const,path};await withOptionalRepositoryArtifactGroupV1({workspace:repository.root,invocation:original,storage:store.storage,control:store.control,phaseControl:phase,requests:[request]},async()=>true);}),{maximumElapsedMilliseconds:110000});}catch(error){failure=error;}
 expect(String(failure)).toContain("Distinct actual artifact group directories required");
},120000);
