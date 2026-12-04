import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {readFile,writeFile,mkdir,readdir,symlink,lstat,unlink} from "node:fs/promises";
import {dirname,join} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";

const source=process.cwd(),moduleRoot="🧰️framework/🛍️products/🦑️repo/🔨️modules",library=moduleRoot+"/📚️library";
const graph=library+"/🏗️build/🕸️graph";
const from=(path:string)=>import(pathToFileURL(join(source,path)).href);
const {privateRepositoryWorkspaceV1}=await from(library+"/🧪️testing/🧫️private-repository/🟦️.ts");
const {generationHostV1}=await from(graph+"/🕰️host/🟦️.ts");
const {readBuildOwnerRegistryV1}=await from(graph+"/🚪️admission/🟦️.ts");
const {createMockHost,ringFiles,seed}=await from(graph+"/🕰️generations/🧪️tests/🏃️world/🟦️.ts");
const {loadGenerationGraphV1}=await from(graph+"/🕰️generations/🔌️load/🟨️.mjs");
const {createIssuedResourceControlV1}=await from("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
const workspace=await privateRepositoryWorkspaceV1("graph"),root=workspace.root;
const here=dirname(fileURLToPath(import.meta.url));
const registryPath=moduleRoot+"/🚀️launcher/🗂️registry/🔣️.json";
const launcher=JSON.parse(await readFile(join(source,registryPath),"utf8"));
const gate=process.env.SEMIO_PROOF_NATIVE_REPO!;
const render=process.env.SEMIO_PROOF_NATIVE_CATALOGUE_OUTPUT==="1";

function query(args:readonly string[],language:"en"|"de"="en"){
 const begin=performance.now();
 const result=Bun.spawnSync([gate,"--repo",root,...args],{cwd:root,env:{...process.env,SEMIO_PROOF_SOURCE:source,SEMIO_PRIVATE_REPOSITORY:root,SEMIO_LANGUAGE:language,SEMIO_REPO_PROFILE:"1"},stderr:"pipe",stdout:"pipe",timeout:20000});
 const elapsedMs=performance.now()-begin;
 const phases=Object.fromEntries(result.stderr.toString().split("\n").map(line=>line.split("\t"))
  .filter(([, ,name])=>/^(?:graph\.(?:current\.|query\.|native-sealed-catalogue$)|fixture\.|nx\.(?:store|runtime-entry)\.|leases\.|door\.|source\.)/u.test(name??""))
  .map(([, ,name,start,elapsed,self])=>[name,{startMs:Number(start),elapsedMs:Number(elapsed),selfMs:Number(self)}]));
 console.log(JSON.stringify({version:1,args,language,elapsedMs,exit:result.exitCode,phases}));
 return result;
}

async function materialize(){
 const paths=[registryPath,launcher.implementation.entries.build.script].map(path=>path.split("/")),parents=new Map<string,Set<string>>();
 for(const path of paths)for(let length=1;length<path.length;length++){
  const key=path.slice(0,length).join("/");
  (parents.get(key)??parents.set(key,new Set()).get(key)!).add(path[length]!);
 }
 for(const [key,omitted] of parents){
  const directory=join(root,key);
  await mkdir(directory,{recursive:true});
  for(const name of await readdir(join(source,key))){
   if(omitted.has(name))continue;
   const link=join(directory,name);
   if(!await lstat(link).then(()=>true,()=>false))await symlink(join(source,key,name),link);
  }
 }
 await writeFile(join(root,"package.json"),'{"workspaces":[]}');
 await writeFile(join(root,"📋️project.json"),'{"name":"graph-fixture","root":".","targets":{}}');
 await writeFile(join(root,registryPath),JSON.stringify(launcher));
 const door=pathToFileURL(join(here,"current-catalogue-fixture-door.ts")).href;
 await writeFile(join(root,launcher.implementation.entries.build.script),`import ${JSON.stringify(door)};\n`);
}

test("actual public native catalogue queries consume the owned generation store",async()=>{
 const files=ringFiles(3),projects=["p0","p1","p2"];
 const sourceFile="pkg/p0/src/index.ts",leaf=JSON.stringify({version:1,files:[sourceFile]}),digest=createHash("sha256").update(leaf).digest("hex");
 let leafPath:string|undefined;
 await seed(root,files);
 for(const name of projects)await writeFile(join(root,"pkg",name,"📋️project.json"),files["pkg/"+name+"/project.json"]);
 const registry=readBuildOwnerRegistryV1({version:1,owners:projects.map(name=>({name,root:"pkg/"+name,manifest:"pkg/"+name+"/📋️project.json",packages:[]})),catalogProviders:[]});
 await writeFile(join(root,"📋️build-owners.json"),JSON.stringify(registry));
 await workspace.invoke(async original=>{
  const phase=createIssuedResourceControlV1(original,"test:publish-query-generation",0);
  const production=generationHostV1(root,original,phase,registry),testHost=createMockHost(root).host;
  const host={...testHost,identity:production.identity,implementationRows:production.implementationRows,storeOptions:production.storeOptions,withShared:production.withShared,clock:production.clock,
   withBuilder:((body,...args)=>production.withBuilder(async(store,control,claim)=>{
    const directory=join(store.root,"build-input-closures");
    await store.recheck();await mkdir(directory,{recursive:true});
    leafPath=join(directory,digest+".json");await writeFile(leafPath,leaf,{flag:"wx"});
    return body(store,control,claim);
   },...args)) as typeof production.withBuilder,
   async discoverPart(...args:Parameters<typeof testHost.discoverPart>){
    const value=await testHost.discoverPart(...args);
    return {...value,parseUnavailable:[{root:"pkg/pending",project:"pending",source:"pkg/pending/project.json",sha256:"a".repeat(64),reason:"fixture unavailable"}],owners:value.owners.map(row=>row.node?{...row,node:{name:row.name,root:row.root,targets:{build:{execution:{kind:"noop"},...(row.name==="p0"?{inputs:[{env:"SEMIO_SOURCE_CLOSURE_"+digest}]}:{})}}}}:row)};
   },
  };
  await loadGenerationGraphV1(host);
 },{owner:"catalogue-fixture-publisher",maximumElapsedMilliseconds:100000,arguments:["graph"]});
 const graph=await workspace.invoke(async original=>{
  const phase=createIssuedResourceControlV1(original,"test:reference-current-generation",0);
  return (await loadGenerationGraphV1(generationHostV1(root,original,phase,registry),{policy:"current"})).graph;
 },{owner:"catalogue-fixture-reference",maximumElapsedMilliseconds:20000,arguments:["graph"]});
 expect(graph.projects.p0.targets.build.inputs).toEqual(["{workspaceRoot}/"+sourceFile]);
 await materialize();
 for(const [args,expected] of [
  [["graph","--graph-policy=current","--json"],graph],
  [["show","projects","--graph-policy=current","--json","--tool=semio"],projects],
  [["show","targets","--graph-policy=current","--json","--tool=nx"],["build"]],
  [["show","project","p2","--graph-policy=current"],{name:"p2",root:"pkg/p2",targets:{build:{execution:{kind:"noop"}}}}],
 ] as const){
  if(process.env.SEMIO_PROOF_CATALOGUE_ONLY==="1"&&args[0]==="graph")continue;
  const result=query(args);
  expect(result.exitCode,result.stderr.toString()).toBe(0);
  expect(JSON.parse(result.stdout.toString())).toEqual(expected);
  if(args[0]==="graph")expect(result.stdout.toString()).toBe(JSON.stringify(graph,null,2)+"\n");
  expect(result.stderr.toString()).toContain(args[0]==="graph"?"graph.native-assembly.served":args[1]==="project"?"graph.native-project.served":"graph.native-sealed-catalogue.served");
  if(args[1]==="projects"||args[1]==="targets"){
   expect(result.stdout.toString()).toBe(JSON.stringify(expected,null,2)+"\n");
   if(render)expect(result.stderr.toString()).toContain("graph.native-catalogue-rendered");
  }
 }
 for(const [language,diagnostic] of [["en","answering from sealed generation"],["de","Antwort aus der versiegelten Generation"]] as const){
  const result=query(["show","targets","--graph-policy","current"],language);
  expect(result.exitCode,result.stderr.toString()).toBe(0);
  expect(result.stdout.toString()).toBe("build\n");
  expect(result.stderr.toString()).toContain(diagnostic);
  expect(result.stderr.toString()).toContain("fixture unavailable");
  expect(result.stderr.toString()).toContain("graph.native-sealed-catalogue.served");
  if(render)expect(result.stderr.toString()).toContain("graph.native-catalogue-rendered");
 }
 const namesFile=query(["show","targets","--graph-policy=current","--file=targets.json"]);
 expect(namesFile.exitCode,namesFile.stderr.toString()).toBe(0);
 const namesPath=namesFile.stdout.toString().trim();
 expect(namesPath.startsWith(root+"/")).toBe(true);
 expect(await readFile(namesPath,"utf8")).toBe(JSON.stringify(["build"],null,2)+"\n");
 expect(namesFile.stderr.toString()).not.toContain("graph.native-catalogue-rendered");
 const file=query(["show","project","p2","--graph-policy=current","--file=project.json"]);
 expect(file.exitCode,file.stderr.toString()).toBe(0);
 const path=file.stdout.toString().trim();
 expect(path.startsWith(root+"/")).toBe(true);
 expect(await readFile(path,"utf8")).toBe(JSON.stringify({name:"p2",root:"pkg/p2",targets:{build:{execution:{kind:"noop"}}}},null,2)+"\n");
 expect(file.stderr.toString()).not.toContain("graph.native-project.served");
 if(process.env.SEMIO_PROOF_CATALOGUE_ONLY!=="1"){
  expect(leafPath).toBeDefined();
  await workspace.invoke(async original=>{
   const phase=createIssuedResourceControlV1(original,"test:remove-private-closure",0),production=generationHostV1(root,original,phase,registry);
   await production.withBuilder(async store=>{await store.recheck();await unlink(leafPath!);},undefined,undefined,"restore");
  },{owner:"catalogue-fixture-remove-leaf",maximumElapsedMilliseconds:20000,arguments:["graph"]});
  const refused=query(["graph","--graph-policy=current","--json"]);
  expect(refused.exitCode).toBe(1);
  expect(refused.stdout.length).toBe(0);
  expect(refused.stderr.toString()).toContain("closure-missing:"+digest);
 }


},110000);
