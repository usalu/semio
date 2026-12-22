import{afterAll,expect,test}from"bun:test";
import{createHash}from"node:crypto";
import{spawnSync}from"node:child_process";
import{existsSync,mkdirSync,mkdtempSync,readFileSync,renameSync,rmSync,writeFileSync}from"node:fs";
import{constants,tmpdir}from"node:os";
import{delimiter,dirname,join}from"node:path";
import vectors from "./🔣️.json" with {type:"json"};
import schema from "../🔣️.json" with {type:"json"};
import{rescueModulePathV1,runStoredGenerationV1,storedGenerationsV1}from"../🟨️.mjs";
import{readdirSync}from"node:fs";

/** 🧯️ Contract: a door whose live sealed modules cannot load still answers from the newest intact stored generation, says so in English and German, and answers 75 when none is intact.
 * @see ../🟨️.mjs */
const sha=(text:string)=>createHash("sha256").update(text).digest("hex"),roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const store=(names:readonly string[],broken:readonly string[]):Readonly<{root:string;digests:Record<string,string>}>=>{
 const root=mkdtempSync(join(tmpdir(),"semio-fallback-")),directory=join(root,...schema.properties.storeDirectory.const.split("/"),sha(schema.properties.doorEntry.const).slice(0,16)),digests:Record<string,string>={};roots.push(root);mkdirSync(directory,{recursive:true});
 const loader="loader",loaderDigest=sha(loader);writeFileSync(join(directory,loaderDigest+".loader.js"),loader);
 const contents=join(root,...schema.properties.storeDirectory.const.split("/"),schema.properties.contentsDirectory.const);
 for(const name of names){const content="content "+name,contentDigest=sha(content),text=`{"version":1,"files":[{"sha256":"${contentDigest}"}]}`;mkdirSync(join(contents,contentDigest.slice(0,schema.properties.contentsFanout.const)),{recursive:true});writeFileSync(join(contents,contentDigest.slice(0,schema.properties.contentsFanout.const),contentDigest),content);digests[name]=sha(text);writeFileSync(join(directory,digests[name]+".json"),broken.includes(name)?text+" torn":text);writeFileSync(join(directory,digests[name]+".seal.json"),JSON.stringify({loader:loaderDigest,entry:schema.properties.doorEntry.const,digest:digests[name]}));}
 const[current,...previous]=names.map(name=>digests[name]!);
 writeFileSync(join(directory,"current.json"),JSON.stringify({version:1,entry:schema.properties.doorEntry.const,digest:current,loader:loaderDigest,previous}));
 return{root,digests};
};
test("generation selection agrees with an independent Python SHA-256 scan",()=>{
 const check=`import hashlib,json,sys
def pick(case):
    for i,name in enumerate(case["generations"]):
        content=("content "+name).encode()
        data=('{"version":1,"files":[{"sha256":"%s"}]}'%hashlib.sha256(content).hexdigest()).encode()
        digest=hashlib.sha256(data).hexdigest()
        stored=data+(b" torn" if name in case["broken"] else b"")
        if hashlib.sha256(stored).hexdigest()==digest: return [digest,i]
    return None
print(json.dumps([pick(case) for case in json.load(sys.stdin)]))`;
 const result=spawnSync("python3",["-I","-c",check],{input:JSON.stringify(vectors.cases),encoding:"utf8"});
 expect(result.status,result.stderr).toBe(0);
 expect(vectors.cases.map(vector=>{
  const {root}=store(vector.generations,vector.broken),row=storedGenerationsV1(root)[0];
  return row?[row.digest,row.rank]:null;
 })).toEqual(JSON.parse(result.stdout));
});

for(const vector of vectors.cases)test(vector.name,async()=>{
 const{root,digests}=store(vector.generations,vector.broken),said:string[]=[],ran:string[]=[];
 const exit=await runStoredGenerationV1({root,argv:["status"],environment:{},error:Error("missing export"),say:(text:string)=>{said.push(text);},spawnDoor:async({generation}:{generation:{digest:string}})=>{ran.push(generation.digest);return 0;}});
 if(vector.runs===null){expect(ran).toEqual([]);expect(exit).toBe(vector.exit!);expect(said.join("")).toContain("no stored generation is intact");expect(said.join("")).toContain("keine gespeicherte Generation ist intakt");return;}
 expect(ran).toEqual([digests[vector.runs]!]);expect(exit).toBe(0);expect(storedGenerationsV1(root)[0]!.rank).toBe(vector.rank!);
 expect(said.join("")).toContain(digests[vector.runs]!.slice(0,12));expect(said.join("")).toContain("missing export");expect(said.join("")).toContain("Gespeicherte Generation");
});
test("a store of another entry is never used",()=>{
 const{root}=store(["c"],[]),directory=join(root,...schema.properties.storeDirectory.const.split("/"),sha(schema.properties.doorEntry.const).slice(0,16));
 writeFileSync(join(directory,"current.json"),JSON.stringify({entry:"other/🟦️.ts",digest:"x",loader:"y",previous:[]}));
 expect(storedGenerationsV1(root)).toEqual([]);
});

test("a current-release command orchestrates from the stored generation when the live tree cannot load",async()=>{
 const{root,digests}=store(["c"],[]),ran:string[]=[];
 const exit=await runStoredGenerationV1({root,argv:["repo","--tool=semio","run","repo-mcp:install"],environment:{},error:Error("test"),say:()=>{},spawnDoor:async({generation}:{generation:{digest:string}})=>{ran.push(generation.digest);return 0;}});
 expect(exit).toBe(0);expect(ran).toEqual([digests.c!]);
});
test("inherited ownership and promotion cannot launch a fallback",async()=>{
 const{root}=store(["c"],[]),spawnDoor=async()=>{throw Error("unexpected fallback spawn");},say=()=>{};
 for(const [argv,environment] of [
  [["repo","status"],{SEMIO_SEALED_PARTITION_PIN:"original"}],
  [["repo","status"],{SEMIO_REPO_SEAL:"promote"}],
 ]as const)expect(await runStoredGenerationV1({root,argv,environment,error:Error("test"),say,spawnDoor})).toBe(schema.properties.unavailableExit.const);
});

const PYTHON_LIST=["import json,sys,os","base=sys.argv[1]","v=sorted(d for d in os.listdir(os.path.join(base,'semio-rescue-probe')) if d.endswith('@@@1'))","print(json.dumps(v[-1][:-4]))"].join("\n");
const cache=(root:string,packages:Readonly<Record<string,readonly string[]>>)=>{for(const[name,versions]of Object.entries(packages))for(const version of versions){const folder=join(root,...schema.properties.downloadsDirectory.const.split("/"),...name.split("/"),version+schema.properties.rescueVersionSuffix.const);mkdirSync(folder,{recursive:true});writeFileSync(join(folder,"package.json"),JSON.stringify({name,version}));writeFileSync(join(folder,"index.js"),"module.exports={version:"+JSON.stringify(version)+"}");}};
test("a stored door resolves its external packages from the download cache while the dependency store dangles, agreeing with an independent resolver",()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-rescue-")),scratch=mkdtempSync(join(tmpdir(),"semio-rescue-tmp-"));roots.push(root,scratch);
 cache(root,{"semio-rescue-probe":["2.2.4","2.2.5"],"left-pad":["1.0.0"]});
 const rescue=rescueModulePathV1(root,{temporary:scratch,packages:["semio-rescue-probe"]});expect(rescue).toBeDefined();
 const directory=rescue!.directory;
 expect(readdirSync(directory!)).toEqual(["semio-rescue-probe"]);
 const probe=join(scratch,"probe.mjs");writeFileSync(probe,'import{createRequire}from"node:module";process.stdout.write(String(createRequire(import.meta.url)("semio-rescue-probe").version));');
 const run=spawnSync(process.execPath,[probe],{env:{...process.env,NODE_PATH:directory!},encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);expect(run.stdout).toBe("2.2.5");
 rescue!.release();
 const node=spawnSync("python3",["-I","-c",PYTHON_LIST,join(root,...schema.properties.downloadsDirectory.const.split("/"))],{encoding:"utf8"});
 expect(JSON.parse(node.stdout)).toBe("2.2.5");
});
test("the rescue directory is passed to the stored door and is absent when the cache holds nothing",async()=>{
 const{root}=store(["c"],[]);let seen:Record<string,string|undefined>|undefined;
 const spawnDoor=async({environment}:{environment:Record<string,string>})=>{seen=environment;return 0;};
 await runStoredGenerationV1({root,argv:["status"],environment:{NODE_PATH:"/x"},error:Error("e"),say:()=>{},rescue:()=>"/rescue",spawnDoor});
 expect(seen!.NODE_PATH?.startsWith("/rescue")).toBe(true);expect(seen!.NODE_PATH).toContain("/x");
 await runStoredGenerationV1({root,argv:["status"],environment:{},error:Error("e"),say:()=>{},rescue:()=>undefined,spawnDoor});
 expect(seen!.NODE_PATH).toBeUndefined();expect(rescueModulePathV1(root)).toBeUndefined();
});

const PYTHON_EXISTS='import json,os,sys; print(json.dumps([os.path.isdir(path) for path in sys.argv[1:]]))';
const present=(...paths:string[]):boolean[]=>{
 const result=spawnSync("python3",["-I","-c",PYTHON_EXISTS,...paths],{encoding:"utf8"});
 expect(result.status,result.stderr).toBe(0);
 return JSON.parse(result.stdout);
};
const withTemporary=<T>(path:string,run:()=>T):T=>{
 const variables=["TMPDIR","TMP","TEMP"],previous=variables.map(name=>process.env[name]);
 for(const name of variables)process.env[name]=path;
 try{return run();}finally{for(const[index,name]of variables.entries()){const value=previous[index];if(value===undefined)delete process.env[name];else process.env[name]=value;}}
};
for(const vector of vectors.rescueLifecycle)test(vector.name,async()=>{
 const{root}=store(["c"],[]),scratch=mkdtempSync(join(root,"temporary-"));
 const foreign=join(mkdtempSync(join(scratch,"semio-rescue-")),"node_modules");
 mkdirSync(foreign,{recursive:true});
 cache(root,{[schema.properties.rescuePackages.const[0]!]:["1.0.0"]});
 const failure=Error("child rejected"),options={root,argv:["status"],environment:{NODE_PATH:foreign},error:Error("e"),say:()=>{}};
 const{promise:child,resolve,reject}=Promise.withResolvers<number>();
 let modules="";
 const run=withTemporary(scratch,()=>runStoredGenerationV1({...options,...(vector.ownership==="borrowed"?{rescue:()=>foreign}:{}),spawnDoor:({environment}:{environment:Record<string,string>})=>{
  const paths=environment.NODE_PATH!.split(delimiter);
  expect(paths.slice(1)).toEqual([foreign]);
  modules=paths[0]!;
  return child;
 }}));
 const [during]=present(modules);
 if(vector.exit===null){reject(failure);await expect(run).rejects.toBe(failure);}else{resolve(vector.exit);expect(await run).toBe(vector.exit);}
 expect([during,...present(dirname(modules),foreign)]).toEqual(vector.directories);
});
test("a partial copy removes its staging tree",()=>{
 const{root}=store(["c"],[]),scratch=mkdtempSync(join(root,"temporary-"));
 cache(root,{"rescue-probe":["1.0.0"],"rescue-probe/conflict":["1.0.0"]});
 writeFileSync(join(root,...schema.properties.downloadsDirectory.const.split("/"),"rescue-probe","1.0.0"+schema.properties.rescueVersionSuffix.const,"conflict"),"file");
 expect(()=>rescueModulePathV1(root,{temporary:scratch,packages:["rescue-probe","rescue-probe/conflict"]})).toThrow();
 expect(readdirSync(scratch)).toEqual([]);
});
test("the real stored child has its packages at exit and leaves no rescue directory",async()=>{
 const{root}=store(["c"],[]),scratch=mkdtempSync(join(root,"temporary-")),generation=storedGenerationsV1(root)[0]!;
 const marker=join(root,"child-modules"),[name]=schema.properties.rescuePackages.const;
 cache(root,{[name!]:["1.0.0"]});
 writeFileSync(generation.loaderFile,'const {writeFileSync}=require("node:fs"); const {delimiter,join}=require("node:path"); process.on("exit",()=>{const modules=process.env.NODE_PATH.split(delimiter)[0];writeFileSync(process.env.TEST_MARKER,JSON.stringify([modules,require(join(modules,'+JSON.stringify(name)+')).version]));}); process.exitCode=9;');
 const run=withTemporary(scratch,()=>runStoredGenerationV1({root,argv:[],environment:{...process.env,TEST_MARKER:marker},error:Error("e"),say:()=>{},generations:[generation]}));
 expect(await run).toBe(9);
 const [modules,version]=JSON.parse(readFileSync(marker,"utf8"));
 expect(version).toBe("1.0.0");
 expect(present(dirname(modules))).toEqual([false]);
});

if(process.platform!=="win32")test("forwarded termination retains the owned rescue until the child closes",async()=>{
 const{root}=store(["c"],[]),scratch=mkdtempSync(join(root,"temporary-")),generation=storedGenerationsV1(root)[0]!;
 const ready=join(root,"child-ready"),marker=join(root,"child-signal"),[name]=schema.properties.rescuePackages.const;
 cache(root,{[name!]:["1.0.0"]});
 writeFileSync(generation.loaderFile,'const {renameSync,writeFileSync}=require("node:fs"); const {delimiter,join}=require("node:path"); const modules=process.env.NODE_PATH.split(delimiter)[0]; process.once("SIGTERM",()=>{writeFileSync(process.env.TEST_MARKER,require(join(modules,'+JSON.stringify(name)+')).version);process.kill(process.pid,"SIGTERM");}); setInterval(()=>{},100); const partial=process.env.TEST_READY+".partial"; writeFileSync(partial,modules); renameSync(partial,process.env.TEST_READY);');
 const prior=process.listeners("SIGTERM");
 const run=withTemporary(scratch,()=>runStoredGenerationV1({root,argv:[],environment:{...process.env,TEST_READY:ready,TEST_MARKER:marker},error:Error("e"),say:()=>{},generations:[generation]}));
 const forward=process.listeners("SIGTERM").find(listener=>!prior.includes(listener));
 try{
  const deadline=Date.now()+2000;
  while(!existsSync(ready)&&Date.now()<deadline)await new Promise(resolve=>setTimeout(resolve,10));
  expect(existsSync(ready)).toBe(true);
  expect(forward).toBeDefined();
  const modules=readFileSync(ready,"utf8");
  expect(present(modules)).toEqual([true]);
  forward!("SIGTERM");
  expect(await run).toBe(128+constants.signals.SIGTERM);
  expect(readFileSync(marker,"utf8")).toBe("1.0.0");
  expect(present(dirname(modules))).toEqual([false]);
  expect(process.listeners("SIGTERM")).toEqual(prior);
 }finally{if(forward&&process.listeners("SIGTERM").includes(forward))forward("SIGTERM");}
});

test("a replacement at an owned path survives release",()=>{
 const{root}=store(["c"],[]),scratch=mkdtempSync(join(root,"temporary-"));
 cache(root,{"rescue-probe":["1.0.0"]});
 const rescue=rescueModulePathV1(root,{temporary:scratch,packages:["rescue-probe"]})!;
 const staging=dirname(rescue.directory);
 renameSync(staging,join(scratch,"moved"));
 mkdirSync(rescue.directory,{recursive:true});
 rescue.release();
 expect(present(rescue.directory)).toEqual([true]);
});

test("a generation whose manifest is intact but whose content is missing or changed is not intact",()=>{
 const {root,digests}=store(["c","p1"],[]),directory=join(root,...schema.properties.storeDirectory.const.split("/")),contentDigest=sha("content c");
 expect(storedGenerationsV1(root).map(row=>row.digest)).toEqual([digests.c!,digests.p1!]);
 const file=join(directory,schema.properties.contentsDirectory.const,contentDigest.slice(0,schema.properties.contentsFanout.const),contentDigest);
 writeFileSync(file,"changed");
 expect(storedGenerationsV1(root).map(row=>row.digest)).toEqual([digests.p1!]);
 rmSync(file);
 expect(storedGenerationsV1(root).map(row=>row.digest)).toEqual([digests.p1!]);
});
