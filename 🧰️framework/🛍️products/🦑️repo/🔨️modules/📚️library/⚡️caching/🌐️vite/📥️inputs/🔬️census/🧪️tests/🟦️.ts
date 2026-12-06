import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {join,relative} from "node:path";
import {readFile,writeFile} from "node:fs/promises";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./🔣️.json" with {type:"json"};
import rowSchema from "../🧬️schema/🔣️.json" with {type:"json"};
import {censusViteArtifactInputsV1,preflightViteArtifactInputsV1,type ViteInputProducePortV1} from "../🟦️.ts";
import {renderRepoErrorV1,isRepoErrorV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";
import {frameworkOsViteArtifactInputsV1} from "../../../../../../../../💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🟦️.ts";
import {frameworkOsViteArtifactProducersV1} from "../../../../../../../../💻️os/🔨️modules/🧑‍💻dev/♻️activation/🌐️serve/🏭️producers/🟦️.ts";
import {stageRepositoryArtifacts,withRepositoryArtifactDestinationV1} from "../../../../📦️artifacts/🟦️.ts";
import {withRepositoryCacheStoreV1} from "../../../../💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts";
import {privateRepositoryWorkspaceV1} from "../../../../../🧪️testing/🧫️private-repository/🟦️.ts";
import {createIssuedResourceControlV1,createRequestedIssuedResourceControlV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

const repository=await privateRepositoryWorkspaceV1();
type Original=Parameters<Parameters<typeof repository.invoke<unknown>>[0]>[0];
const selection={version:1,mode:"prototype",renderer:"react",command:"serve",engines:"renderer"},sha256=(value:string)=>createHash("sha256").update(value).digest("hex");

test("one startup pass reports every missing renderer and font input, schedules exactly their producers, and proves every receipt afterwards",async()=>{
 const ajv=new Ajv({strict:true}),db=new Database(":memory:");
 await repository.prepare("leases","products");
 const source=join(await repository.scratch("vite-census-"),"fixture.bin");
 await writeFile(source,fixture.content);
 const invoke=<T,>(body:Parameters<typeof repository.invoke<T>>[0])=>repository.invoke(body,{owner:"vite-input-census-law",maximumElapsedMilliseconds:150000});
 const {requests,producers}=await invoke(original=>withRepositoryCacheStoreV1(repository.root,"products",original,createIssuedResourceControlV1(original,"fixture:products",0),async store=>({requests:frameworkOsViteArtifactInputsV1(store.root,selection),producers:frameworkOsViteArtifactProducersV1(store.root,selection),root:store.root})));
 const publish=(original:Original,control:Parameters<typeof createRequestedIssuedResourceControlV1>[0],rows:typeof requests)=>withRepositoryCacheStoreV1(repository.root,"products",original,control,async(store,phase)=>{
  for(const request of rows)await withRepositoryArtifactDestinationV1({workspace:repository.root,invocation:store.invocation,storage:store.storage,control:store.control,phaseControl:phase,directory:request.path},destination=>stageRepositoryArtifacts(destination,request.owner,new Map([["fixture.bin",source]])));
 });
 const preflight=<T,>(run:(original:Original,control:ReturnType<typeof createIssuedResourceControlV1>)=>Promise<T>)=>invoke(original=>run(original,createIssuedResourceControlV1(original,"fixture:census",0)));
 const options=(original:Original,control:ReturnType<typeof createIssuedResourceControlV1>,produce?:ViteInputProducePortV1,rows=requests)=>({workspace:repository.root,invocation:original,control,requests:rows,producers,...(produce?{produce}:{})});
 try{
  const first=await preflight((original,control)=>censusViteArtifactInputsV1(options(original,control)));
  db.exec("CREATE TABLE expected(path TEXT PRIMARY KEY,target TEXT)");
  for(const row of fixture.rows)db.query("INSERT INTO expected VALUES(?,?)").run(row.path,row.target);
  expect(first.map(row=>({path:row.path,target:row.producer}))).toEqual(db.query<{path:string;target:string},[]>("SELECT path,target FROM expected ORDER BY path").all());
  for(const row of first){expect(ajv.validate(rowSchema,row),JSON.stringify(ajv.errors)).toBe(true);expect(row.state).toBe("missing");}

  const refusal=await preflight((original,control)=>preflightViteArtifactInputsV1(options(original,control))).then(()=>undefined,error=>error);
  expect(isRepoErrorV1(refusal)).toBe(true);
  expect(refusal.key).toBe("caching.vite.inputs-incomplete");
  expect(refusal.values).toMatchObject({count:4,total:4});
  for(const language of ["en","de"]){const text=renderRepoErrorV1(refusal,language);for(const row of fixture.rows)expect(text).toContain(row.path);}
  expect(renderRepoErrorV1(refusal,"en")).not.toBe(renderRepoErrorV1(refusal,"de"));

  await preflight((original,control)=>publish(original,control,requests.filter(row=>fixture.firstPublished.some(path=>row.path.endsWith(path)))));
  const calls:string[][]=[];
  const rows=await preflight((original,control)=>preflightViteArtifactInputsV1(options(original,control,async(targets,phase)=>{calls.push([...targets]);await publish(original,phase,requests.filter(row=>!fixture.firstPublished.some(path=>row.path.endsWith(path))));})));
  const missing=fixture.rows.filter(row=>!fixture.firstPublished.includes(row.path)).map(row=>row.target).sort();
  expect(calls).toEqual([missing]);
  expect(rows.map(row=>row.state)).toEqual(["ready","ready","ready","ready"]);
  for(const row of rows){
   const manifest=createHash("sha256").update(await readFile(join(requests.find(request=>request.path.endsWith(row.path))!.path,".semio-artifact.json"))).digest("hex");
   expect(row.outputDigest,row.path).toBe(sha256(".semio-artifact.json\0"+manifest+"\nfixture.bin\0"+sha256(fixture.content)+"\n"));
  }

  const clean:string[][]=[];
  await preflight((original,control)=>preflightViteArtifactInputsV1(options(original,control,async targets=>{clean.push([...targets]);})));
  expect(clean).toEqual([]);

  const foreign=requests.map((row,index)=>index===0?{...row,owner:row.owner+":foreign"}:row),again:string[][]=[];
  const rejected=await preflight((original,control)=>preflightViteArtifactInputsV1(options(original,control,async targets=>{again.push([...targets]);},foreign))).then(()=>undefined,error=>error);
  expect(rejected.key).toBe("caching.vite.inputs-produced-incomplete");
  expect(rejected.values).toMatchObject({count:1,total:4});
  expect(again).toEqual([[producers.find(row=>row.path===foreign[0]!.path)!.target]]);

  const cancelled:string[][]=[];
  await expect(invoke(original=>preflightViteArtifactInputsV1(options(original,createRequestedIssuedResourceControlV1(createIssuedResourceControlV1(original,"fixture:census",0),0,AbortSignal.abort(new Error("fixture cancellation"))),async targets=>{cancelled.push([...targets]);})))).rejects.toThrow();
  expect(cancelled).toEqual([]);
 }finally{db.close();}
},180000);
