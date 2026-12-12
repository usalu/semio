import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {spawnSync} from "node:child_process";
import {READY_STAGES_V1,readyDependencyScopesV1,readyDerivedInodesV1,readyProjectRootsV1,readyScopeOwnersV1,readyScopesOfStageV1,readyStagesForRootV1,type ReadyStageV1} from "../../🟦️.ts";
import {requireTestToolV1} from "../../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import corpus from "./📋️scope-fixture.json" with {type:"json"};

const put=(root:string,path:string,text:string)=>{mkdirSync(join(root,path,".."),{recursive:true});writeFileSync(join(root,path),text);};
const checkout=():string=>{
 const root=mkdtempSync(join(tmpdir(),"semio-scopes-"));
 put(root,"package.json","{}");put(root,"bun.lock",corpus.rootLock.join("\n")+"\n");
 for(const [owner,lines] of Object.entries(corpus.ownerLockLines)){put(root,`${owner}/package.json`,"{}");put(root,`${owner}/bun.lock`,"x\n".repeat(lines));}
 put(root,`${corpus.manifestWithoutLock}/package.json`,"{}");
 const projectFile=schema.definitions.Policy.const.scopeDerivation.projectFile;
 for(const [path,name] of Object.entries(corpus.projects))put(root,`${path}/${projectFile}`,JSON.stringify({name}));
 return root;
};
const stage=(projects:string):ReadyStageV1[]=>[
 {name:"dependencies",kind:"repo",arguments:["dependencies","sync","--all"],timeoutMilliseconds:1,inputs:[],bootstrapInput:false},
 {name:"workspace",kind:"repo",arguments:["run-many",`--projects=${projects}`,"--targets=build"],timeoutMilliseconds:1,inputs:[],bootstrapInput:false}];
const python=(root:string):string[]=>JSON.parse(spawnSync(requireTestToolV1("python"),["-I","-c","import json,os,sys\nr=sys.argv[1]\nprint(json.dumps(sorted(['.']+[d for d in os.listdir(r) if not d.startswith('.') and d!='node_modules' and os.path.isfile(os.path.join(r,d,'bun.lock')) and os.path.isfile(os.path.join(r,d,'package.json'))])))",root],{encoding:"utf8"}).stdout);

test("owners are the root and every top folder with its own manifest and lockfile, like an independent python listing",async()=>{
 const root=checkout();
 try{expect(await readyScopeOwnersV1(root)).toEqual(python(root));expect(await readyScopeOwnersV1(root)).toEqual([".","alpha","beta"]);}finally{rmSync(root,{recursive:true,force:true});}
});
test("project folders come from the project files and never from build output",async()=>{
 const root=checkout();
 try{
  const rule=schema.definitions.Policy.const.scopeDerivation,found=await readyProjectRootsV1(root,corpus.find);
  const reference=spawnSync(requireTestToolV1("python"),["-I","-c",`
import json, os, sys
root, rule, names = sys.argv[1], json.loads(sys.argv[2]), set(json.loads(sys.argv[3]))
found = {}
for path, dirs, files in os.walk(root):
    dirs[:] = [d for d in dirs if not d.startswith(".") and d not in rule["skip"]]
    if rule["projectFile"] in files:
        with open(os.path.join(path, rule["projectFile"]), encoding="utf-8") as source:
            name = json.load(source).get(rule["nameKey"])
        if name in names:
            relative = os.path.relpath(path, root)
            found[name] = "" if relative == "." else relative.replace(os.sep, "/")
print(json.dumps(sorted(found.items())))
`,root,JSON.stringify(rule),JSON.stringify(corpus.find)],{encoding:"utf8"});
  expect(reference.status,reference.stderr).toBe(0);
  expect([...found.entries()].sort()).toEqual(JSON.parse(reference.stdout));
  expect([...found.entries()].sort()).toEqual(corpus.roots.map((row:string[]):[string,string]=>{const [name,scope]=row;if(name===undefined||scope===undefined)throw Error("A root pair is required");return[name,scope];}));
 }finally{rmSync(root,{recursive:true,force:true});}
});
test("a plan needs the root and the owners of its projects, and falls back to every owner when it cannot tell",async()=>{
 const root=checkout();
 try{
  expect(await readyDependencyScopesV1(root,stage("lib"))).toEqual(["."]);
  expect(await readyDependencyScopesV1(root,stage("lib,app"))).toEqual([".","alpha"]);
  expect(await readyDependencyScopesV1(root,stage("app,tool"))).toBeNull();
  expect(await readyDependencyScopesV1(root,stage("app,absent"))).toBeNull();
  expect(await readyDependencyScopesV1(root,[stage("app")[0]!])).toBeNull();
 }finally{rmSync(root,{recursive:true,force:true});}
});
test("the dependency stage is rewritten to one --scope per owner and its inode need counts only those lockfiles",async()=>{
 const root=checkout();
 try{
  const plan=await readyStagesForRootV1(stage("lib,app"),root),row=plan.find(item=>item.name==="dependencies")!;
  expect(row.arguments).toEqual(["dependencies","sync","--scope",".","--scope","alpha"]);
  expect(readyScopesOfStageV1(plan,"dependencies")).toEqual([".","alpha"]);
  expect(readyScopesOfStageV1(stage("lib"),"dependencies")).toBeNull();
  expect(await readyStagesForRootV1(stage("app,tool"),root)).toEqual(stage("app,tool"));
  const all=readyDerivedInodesV1("dependencies",root)!,part=readyDerivedInodesV1("dependencies",root,[".","alpha"])!;
  expect(all).toBe(Math.ceil(33*3.6));
  expect(part).toBe(Math.ceil(13*3.6));
  expect(readyDerivedInodesV1("tools",root,["."])).toBeNull();
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the declared workspace stage of this checkout needs the root and the owner of the norm plugin only",async()=>{
 let root=import.meta.dir;while(root!==dirname(root)&&!(existsSync(join(root,"bun.lock"))&&existsSync(join(root,"nx.json"))))root=dirname(root);
 if(!existsSync(join(root,"nx.json")))return;
 const owners=await readyDependencyScopesV1(root,READY_STAGES_V1);
 expect(owners).toEqual([".","✏️s"]);
 const plan=await readyStagesForRootV1(READY_STAGES_V1,root);
 expect(plan.find(row=>row.name==="dependencies")!.arguments).toEqual(["dependencies","sync","--scope",".","--scope","✏️s"]);
 expect(readyDerivedInodesV1("dependencies",root,owners)!).toBeLessThan(readyDerivedInodesV1("dependencies",root)!/2);
},120000);

test("scope discovery yields to another turn and honours cancellation before returning any result",async()=>{
 const root=checkout(),stop=new AbortController(),reason=Error("leave scope discovery");
 try{
  for(let i=0;i<256;i++)put(root,`many/${i}/📋️project.json`,JSON.stringify({name:`project-${i}`}));
  let tick=false;
  setImmediate(()=>{tick=true;stop.abort(reason);});
  const result=readyProjectRootsV1(root,["absent"],{signal:stop.signal});
  expect(result).toBeInstanceOf(Promise);
  await expect(result).rejects.toBe(reason);
  expect(tick).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("an exhausted entry allowance leaves unexplored projects unknown",async()=>{
 const root=checkout();
 try{
  expect([...(await readyProjectRootsV1(root,["tool"],{maximumEntries:1})).entries()]).toEqual([]);
 }finally{rmSync(root,{recursive:true,force:true});}
});
