import {registeredToolExecutableV1} from "../../../🧰️tools/🏃️run/🟦️.ts";
import{test,expect}from"bun:test";
import{mkdtempSync,mkdirSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{spawn}from"node:child_process";
import Ajv from"ajv";
import{ensureCargoLockV1,ensureCargoRegistryV1,cargoLockedArchivesV1,cargoRegistryMissingV1,cargoLockDeduplicatedV1,cargoLockMissingPathManifestV1,cargoLockStaleOutputV1,cargoLockMissingCrateV1,CargoLockRefusedV1,type CargoLockOutcomeV1,type CargoLockPortV1,type CargoLockRunV1}from"../🟦️.ts";
import schema from"../🧬️schema/🔣️.json";
import corpus from"./🧫️fixtures/🔣️.json";
import vectors from"../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🔒️lock/📥️registry/🧪️tests/🧫️fixtures/🔣️.json";
import nativeSchema from"../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🔒️lock/🧬️schema/lock.json";
import recovery from"./🧫️fixtures/recovery.json";
import recoverySchema from"./🧫️fixtures/recovery.schema.json";

test("a replica-stale verification receives one bounded recovery under the original lease",async()=>{
 expect(new Ajv({strict:true}).validate(recoverySchema,recovery)).toBe(true);
 const {Database}=await import("bun:sqlite"),db=new Database(":memory:");
 try{for(const row of recovery){
  const calls:string[]=[],results=[...row.results];let held=false,releases=0;
  const port:CargoLockPortV1={run:async args=>{if(args[0]==="locate-project")return{status:0,stdout:"/w/Cargo.toml\n",stderr:""};expect(held).toBe(true);calls.push(args.includes("--locked")?"probe":"update");const result=results.shift();if(result===undefined)throw Error("unexpected Cargo call");return{status:result==="ok"?0:result==="cancelled"?null:101,signal:result==="cancelled"?"SIGINT":null,stdout:"",stderr:result==="stale"?"error: cannot update the lock file because --locked was passed":result==="error"?"error: permission denied":""};},tryHold:async()=>{held=true;return{release(){held=false;releases++;}};},pause:async()=>{},report:()=>{}};
  const result=await ensureCargoLockV1({workspaceRoot:"/w",manifest:"/w/Cargo.toml",receiptDirectory:null,language:"en",offline:true,force:true,refresh:!row.immutable,immutable:row.immutable},port).catch(()=>"refused");
  expect(result,row.name).toBe(row.outcome);expect(calls,row.name).toEqual(row.calls);expect(results,row.name).toEqual([]);expect(releases,row.name).toBe(1);
  const oracle=db.query("select case when ?1=0 and ?2='stale' then 2 else 1 end as updates").get(row.immutable?1:0,row.results[2]??"") as {updates:number};
  if(!row.immutable)expect(calls.filter(call=>call==="update").length,row.name).toBe(oracle.updates);
 }}finally{db.close();}
});

type Expectation={outcomes?:CargoLockOutcomeV1[];cargoCalls?:number;oracle?:"locked-ok"|"locked-stale";refusedCrate?:string};
type LockCase={name:string;files:Readonly<Record<string,string>>;manifest?:string;online?:boolean;steps:readonly{do:string;files?:Readonly<Record<string,string>>;expect:Expectation}[]};
const cases=corpus.cases as unknown as readonly LockCase[];

const cargo=(args:readonly string[],cwd:string,env:Record<string,string>):Promise<CargoLockRunV1>=>new Promise(done=>{
 const child=spawn(registeredToolExecutableV1("cargo"),[...args],{cwd,env:{...process.env,...env},stdio:["ignore","pipe","pipe"]});let stdout="",stderr="";
 child.stdout.on("data",chunk=>{stdout+=chunk;});child.stderr.on("data",chunk=>{stderr+=chunk;});child.on("close",(status,signal)=>done({status,signal,stdout,stderr}));
});
const lease=new Set<string>();
const portFor=(root:string,env:Record<string,string>,calls:{count:number},lines:string[]):CargoLockPortV1=>({
 async run(args){calls.count++;return cargo(args,root,env);},
 async tryHold(resource){if(lease.has(resource))return null;lease.add(resource);return{release:()=>{lease.delete(resource);}};},
 pause:milliseconds=>new Promise(done=>setTimeout(done,milliseconds)),
 report:line=>{lines.push(line);},
});
const oracle=async(root:string,manifest:string,env:Record<string,string>,expected:"locked-ok"|"locked-stale")=>{
 const run=await cargo(["metadata","--format-version=1","--locked","--offline","--no-deps","--manifest-path",manifest],root,env),probe=await cargo(["update","--workspace","--locked","--offline","--manifest-path",manifest],root,env);
 expect(run.status===0||expected==="locked-stale").toBe(true);expect(probe.status===0).toBe(expected==="locked-ok");
 if(expected==="locked-stale")expect(cargoLockStaleOutputV1(probe.stderr)).toBe(true);
};

test("the lock corpus is closed under its schema",()=>{for(const row of corpus.cases)expect(new Ajv({strict:true}).validate(schema.definitions.Case,row)).toBe(true);});

test("stale and missing-crate markers read the real Cargo diagnostics",()=>{
 expect(cargoLockStaleOutputV1("error: cannot update the lock file /x/Cargo.lock because --locked was passed to prevent this")).toBe(true);
 expect(cargoLockStaleOutputV1("error: cannot create the lock file /x/Cargo.lock because --locked was passed")).toBe(true);
 expect(cargoLockStaleOutputV1("error: no matching package named `axum` found")).toBe(false);
 expect(cargoLockMissingCrateV1("error: no matching package named `axum` found\nlocation searched: crates.io index")).toBe("axum");
 expect(cargoLockMissingCrateV1("error: failed to select a version for the requirement `tokio = \"^9\"`")).toBe("tokio");
 expect(cargoLockMissingCrateV1("error: something else")).toBeNull();
});

for(const row of cases)test("Cargo lock currency: "+row.name,async()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-lock-")),home=join(root,".home"),receipts=join(root,".receipts"),env={CARGO_HOME:home,CARGO_TARGET_DIR:join(root,".target")},calls={count:0},lines:string[]=[];
 const write=(files:Readonly<Record<string,string>>)=>{for(const[name,body]of Object.entries(files)){mkdirSync(dirname(join(root,name)),{recursive:true});writeFileSync(join(root,name),body);}};
 const manifest=join(root,row.manifest??"Cargo.toml"),online=row.online===true;
 const request=(force=false)=>({workspaceRoot:root,manifest,receiptDirectory:receipts,language:"en" as const,offline:!online,force,refresh:true});
 try{
  mkdirSync(home,{recursive:true});write(row.files);
  for(const step of row.steps){
   const expect_=step.expect;
   if(step.do==="write")write(step.files!);
   else{
    calls.count=0;
    if(expect_.refusedCrate){
     const failure=await ensureCargoLockV1(request(),portFor(root,env,calls,lines)).then(()=>null,error=>error);
     expect(failure).toBeInstanceOf(CargoLockRefusedV1);expect(failure.crate).toBe(expect_.refusedCrate);
     expect(failure.texts.en).toContain(expect_.refusedCrate);expect(failure.texts.de).toContain(expect_.refusedCrate);expect(failure.texts.en).not.toBe(failure.texts.de);
    }else{
     const outcomes=step.do==="ensure-concurrent"?await Promise.all([0,1,2,3].map(()=>ensureCargoLockV1(request(),portFor(root,env,calls,lines)))):[await ensureCargoLockV1(request(step.do==="ensure-force"),portFor(root,env,calls,lines))];
     expect([...outcomes].sort()).toEqual([...expect_.outcomes!].sort());
    }
    if(expect_.cargoCalls!==undefined)expect(calls.count).toBe(expect_.cargoCalls);
   }
   if(expect_.oracle)await oracle(root,manifest,env,expect_.oracle);
  }
  if(!row.steps.some(step=>step.expect.refusedCrate))expect(lines.some(line=>line.includes("Cargo.lock"))).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
},120000);

import{Database}from"bun:sqlite";
import diagnostics from"./🧫️fixtures/🧾️diagnostic.json";
import offline from"./🧫️fixtures/offline.json";
test("offline Cargo refusal names the actual Cargo synchronization target",async()=>{
 const calls:string[][]=[],port:CargoLockPortV1={run:async args=>{calls.push([...args]);return args[0]==="locate-project"?{status:0,stdout:"/w/Cargo.toml\n",stderr:""}:{status:101,stdout:"",stderr:offline.stderr};},tryHold:async()=>({release(){}}),pause:async()=>{},report:()=>{}};
 const failure=await ensureCargoLockV1({workspaceRoot:"/w",manifest:"/w/Cargo.toml",receiptDirectory:null,language:"en",offline:true,force:true,refresh:true},port).then(()=>null,error=>error);expect(failure).toBeInstanceOf(CargoLockRefusedV1);expect(failure.crate).toBe(offline.crate);for(const language of ["en","de"] as const){expect(failure.texts[language]).toContain(offline.command);expect(failure.texts[language]).not.toContain(offline.obsolete);}expect(calls.every(args=>args[0]==="locate-project"||args.includes("--offline"))).toBe(true);
 const db=new Database(":memory:");try{const project=JSON.parse(readFileSync(join(process.cwd(),"📋️project.json"),"utf8")),row=db.query("select json_extract(?1,'$.name') name,json_extract(?1,'$.targets.'||?2||'.options.command') command").get(JSON.stringify(project),offline.target) as {name:string;command:string};expect(row.name).toBe("workspace");expect(row.command).toMatch(/sync cargo$/u);}finally{db.close();}
});
test("lock refusal retains bounded original resolver streams and nested causes",async()=>{
 const ajv=new Ajv({strict:true}),validCase=ajv.compile(schema.definitions.DiagnosticCase),validDiagnostic=ajv.compile(schema.definitions.Diagnostic),db=new Database(":memory:"),policy=schema.definitions.Policy.const;
 const oracle=db.query("WITH RECURSIVE ends(n,pos) AS (SELECT 0,0 UNION ALL SELECT n+1,pos+instr(substr(?1,pos+1),char(10)) FROM ends WHERE n<?3 AND instr(substr(?1,pos+1),char(10))>0) SELECT substr(?1,1,min(?2,coalesce((SELECT pos FROM ends WHERE n=?3),length(?1)))) AS value");
 try{for(const row of diagnostics.cases){
  expect(validCase(row)).toBe(true);const run={status:row.status,signal:row.signal,stderr:row.stderr.repeat(row.repeat),stdout:row.stdout.repeat(row.repeat)};let released=0;
  const updates:boolean[]=[],reports:string[]=[];
  const port:CargoLockPortV1={run:async args=>{if(args[0]==="locate-project")return{status:0,stdout:"/original/Cargo.toml\n",stderr:""};updates.push(!args.includes("--locked"));return run;},tryHold:async()=>({release:()=>{released++;}}),pause:async()=>{},report:line=>reports.push(line)};
  const failure=await ensureCargoLockV1({workspaceRoot:"/original",manifest:"/original/Cargo.toml",receiptDirectory:null,language:"en",offline:false,force:true,refresh:true},port).then(()=>null,error=>error);
  expect(failure).toBeInstanceOf(CargoLockRefusedV1);const cause=failure.cause;
  expect(validDiagnostic(cause)).toBe(true);expect(Object.isFrozen(cause)).toBe(true);expect(cause.status).toBe(run.status);expect(cause.signal).toBe(run.signal);
  for(const stream of["stderr","stdout"]as const){const expected=oracle.get(run[stream],policy.diagnosticCharacters,policy.diagnosticLines)as{value:string};expect(cause[stream]).toBe(expected.value);expect(Buffer.from(cause[stream],"utf8").toString("utf8")).toBe(cause[stream]);expect([...cause[stream]].length).toBeLessThanOrEqual(policy.diagnosticCharacters);}
  expect(Buffer.from(failure.texts.en,"utf8").toString("utf8")).toBe(failure.texts.en);expect(Buffer.from(failure.texts.de,"utf8").toString("utf8")).toBe(failure.texts.de);expect(cause.truncated).toBe(cause.stderr!==run.stderr||cause.stdout!==run.stdout);expect(released).toBe(1);
  const refresh=db.query("SELECT ? IS NOT NULL AS allowed").get(row.status) as {allowed:0|1};
  expect(updates.includes(true)).toBe(Boolean(refresh.allowed));
  if(row.status===null){expect(reports).toEqual([]);expect(failure.texts.en).toContain("was interrupted");expect(failure.texts.de).toContain("wurde unterbrochen");if(row.signal){expect(failure.texts.en).toContain(row.signal);expect(failure.texts.de).toContain(row.signal);if(!run.stderr&&!run.stdout)expect(failure.texts.en).toEndWith(row.signal);}}
  if(row.name==="nested-manifest-cause"){expect(Bun.inspect(failure)).toContain("package workspace root is missing");expect(failure.diagnostic).toBe(cause);expect(cause.stderr).toContain("package workspace root is missing");expect(failure.texts.en).not.toContain("package workspace root is missing");}
 }}finally{db.close();}
});


test("registry discovery retains an interrupted child signal",async()=>{
 const calls:string[][]=[],port:CargoLockPortV1={run:async args=>{calls.push([...args]);return{status:null,signal:"SIGKILL",stdout:"",stderr:""};},tryHold:async()=>{throw Error("no lease after interruption");},pause:async()=>{},report:()=>{}};
 const failure=await ensureCargoRegistryV1({manifest:"/w/Cargo.toml",home:"/home",language:"en",offline:false},port).then(()=>null,error=>error);
 expect(failure).toBeInstanceOf(CargoLockRefusedV1);expect(failure.diagnostic.signal).toBe("SIGKILL");expect(failure.message).toContain("SIGKILL");expect(calls).toHaveLength(1);
});

test("the missing path manifest is recognised from the OS error code, not from the English text, on every platform",()=>{
 const wrap=(cause:string)=>"error: failed to get `x` as a dependency\n\nCaused by:\n  failed to read `C:\\w\\x\\Cargo.toml`\n\nCaused by:\n  "+cause+"\n";
 for(const cause of ["No such file or directory (os error 2)","Das System kann die angegebene Datei nicht finden. (os error 2)","The system cannot find the path specified. (os error 3)","Le fichier specifie est introuvable. (os error 2)"])expect(cargoLockMissingPathManifestV1(wrap(cause)),cause).toBe("C:\\w\\x\\Cargo.toml");
 expect(cargoLockMissingPathManifestV1(wrap("Permission denied (os error 13)"))).toBeNull();
});

/** 🕳️ act13: a peer declared a path dependency on a crate that was not created yet; the refresh went online for it ("missing from the shared registry") and failed minutes later. The refusal now says what it is, at once. */
test("a path dependency whose manifest does not exist is refused at once as such, without going online",async()=>{
 const stderr="error: failed to get `semio-os-store-test-support` as a dependency of package `semio-os-store-presence v0.1.0 (/w/presence)`\n\nCaused by:\n  failed to load source for dependency `semio-os-store-test-support`\n\nCaused by:\n  unable to update /w/presence/test-support\n\nCaused by:\n  failed to read `/w/presence/test-support/Cargo.toml`\n\nCaused by:\n  No such file or directory (os error 2)\n";
 expect(cargoLockMissingPathManifestV1(stderr)).toBe("/w/presence/test-support/Cargo.toml");expect(cargoLockMissingPathManifestV1("error: no matching package named `serde` found")).toBeNull();expect(cargoLockMissingCrateV1(stderr)).toBe("semio-os-store-test-support");
 const calls:string[][]=[],lines:string[]=[];
 const port:CargoLockPortV1={run:async args=>{calls.push([...args]);return args[0]==="locate-project"?{status:0,stdout:"/w/Cargo.toml\n",stderr:""}:{status:101,stdout:"",stderr};},tryHold:async()=>({release(){}}),pause:async()=>undefined,report:line=>lines.push(line)};
 const failure=await ensureCargoLockV1({workspaceRoot:"/w",manifest:"/w/presence/Cargo.toml",receiptDirectory:null,language:"en",offline:false,force:true,refresh:true},port).then(()=>null,error=>error);
 expect(failure).toBeInstanceOf(CargoLockRefusedV1);expect((failure as CargoLockRefusedV1).texts.en).toContain("whose manifest does not exist");expect((failure as CargoLockRefusedV1).texts.de).toContain("Manifest nicht existiert");
 expect(calls.filter(call=>call[0]==="update"&&!call.includes("--offline")).length,"no online update was tried").toBe(0);
});

test("duplicate lock rows: a repeated registry row keeps one copy, a repeated path row is dropped for regeneration",()=>{
 const row=(name:string,source?:string,extra="")=>"[[package]]\nname = \""+name+"\"\nversion = \"0.1.0\"\n"+(source?"source = \""+source+"\"\n":"")+extra+"\n";
 const crates="registry+https://github.com/rust-lang/crates.io-index",head="version = 3\n\n";
 const clean=head+row("a")+row("serde",crates);expect(cargoLockDeduplicatedV1(clean)).toEqual({text:null,dropped:[]});
 const result=cargoLockDeduplicatedV1(head+row("a")+row("serde",crates)+row("a",undefined,"dependencies = []\n")+row("serde",crates)+row("b"));
 expect(result.dropped).toEqual(["a","serde"]);expect(result.text).toBe(head+row("serde",crates)+row("b"));
 expect(cargoLockDeduplicatedV1(result.text!).text).toBeNull();
});

/** ♻️ A refresh whose resolved graph is unchanged writes nothing: the lock keeps its bytes and its modification time, no resolving `update` runs, and a repeat costs no Cargo call at all. */
test("a refresh of a current lock is a no-op: no write, no resolving update, no call on repeat",async()=>{
 const{mkdtempSync,statSync,utimesSync}=await import("node:fs"),root=mkdtempSync(join(tmpdir(),"semio-lock-noop-")),lock=join(root,"Cargo.lock"),manifest=join(root,"Cargo.toml"),receipts=join(root,".receipts");
 try{
  writeFileSync(manifest,'[workspace]\nmembers = []\n');writeFileSync(lock,"# lock\nversion = 4\n");utimesSync(lock,new Date(1_000_000),new Date(1_000_000));
  const before={bytes:readFileSync(lock,"utf8"),mtimeMs:statSync(lock).mtimeMs},calls:string[][]=[];
  const port:CargoLockPortV1={
   async run(args){calls.push([...args]);if(args[0]==="locate-project")return{status:0,stdout:manifest+"\n",stderr:""};if(args[0]==="metadata")return{status:0,stdout:JSON.stringify({packages:[]}),stderr:""};return{status:args[0]==="update"&&args.includes("--locked")?0:1,stdout:"",stderr:""};},
   async tryHold(){return{release(){}};},pause:async()=>{},report:()=>{},
  };
  const request={workspaceRoot:root,manifest,receiptDirectory:receipts,language:"en" as const,offline:true,force:false};
  expect(await ensureCargoLockV1(request,port)).toBe("current");
  expect(calls.filter(call=>call[0]==="update").every(call=>call.includes("--locked"))).toBe(true);
  expect({bytes:readFileSync(lock,"utf8"),mtimeMs:statSync(lock).mtimeMs}).toEqual(before);
  calls.length=0;
  expect(await ensureCargoLockV1(request,port)).toBe("current");expect(calls).toEqual([]);
  expect({bytes:readFileSync(lock,"utf8"),mtimeMs:statSync(lock).mtimeMs}).toEqual(before);
 }finally{rmSync(root,{recursive:true,force:true});}
});

type RegistryVectorV1={name:string;home:string;offline:boolean;fetch:{status:number|null;adds:string|unknown[];stderr?:string};calls:string[][];lines:string[];result:{fetched?:number;crate?:string;marker?:string[];cancelled?:boolean}};
type RegistryFilesV1=Readonly<Record<string,string|undefined>>;
type RegistryHomeV1={name:string;files:RegistryFilesV1;missing:string[]};
const homes:readonly RegistryHomeV1[]=vectors.homes;
const homeFiles=(name:string):RegistryFilesV1=>homes.find(row=>row.name===name)!.files;
const writeHome=(home:string,files:RegistryFilesV1):void=>{for(const[path,body]of Object.entries(files)){if(body===undefined)continue;mkdirSync(dirname(join(home,path)),{recursive:true});writeFileSync(join(home,path),body);}};

/** 🧪️ Both routes read one data source: the registry vectors the native Rust test also drives, and the one lock schema both copies must keep equal. */
test("the TypeScript registry route equals the language-agnostic vectors the native route is tested with",async()=>{
 expect(nativeSchema.definitions.Policy).toEqual(schema.definitions.Policy);expect(nativeSchema.definitions.Messages).toEqual(schema.definitions.Messages);
 const found=cargoLockedArchivesV1(vectors.lock);expect(found.map(row=>[...row])).toEqual(vectors.archives);
 const regex=[...vectors.lock.matchAll(/^name = "([^"]+)"\nversion = "([^"]+)"\nsource = "(?:registry|sparse)\+/gmu)].map(row=>[row[1]!,row[2]!] as const).sort((left,right)=>left[0]<right[0]?-1:left[0]>right[0]?1:left[1]<right[1]?-1:left[1]>right[1]?1:0);
 expect(regex.filter((row,at)=>at===0||row[0]!==regex[at-1]![0]||row[1]!==regex[at-1]![1]).map(row=>[...row])).toEqual(found.map(row=>[...row]));
 for(const row of homes){const home=mkdtempSync(join(tmpdir(),"registry-home-"));try{writeHome(home,row.files);expect(cargoRegistryMissingV1(home,found),row.name).toEqual(row.missing);}finally{rmSync(home,{recursive:true,force:true});}}
 for(const language of["en","de"] as const)for(const row of vectors.ensure as unknown as readonly RegistryVectorV1[]){
  const root=mkdtempSync(join(tmpdir(),"registry-root-")),home=mkdtempSync(join(tmpdir(),"registry-home-")),manifest=join(root,"Cargo.toml"),lock=join(root,"Cargo.lock"),calls:string[][]=[],lines:string[]=[];
  try{
   writeFileSync(lock,vectors.lock);writeFileSync(manifest,"[workspace]\n");writeHome(home,homeFiles(row.home));
   const before=readFileSync(lock,"utf8"),adds=typeof row.fetch.adds==="string"?homeFiles(row.fetch.adds):{};
   const port:CargoLockPortV1={
    async run(args){calls.push([...args]);if(args[0]==="locate-project")return{status:0,stdout:manifest+"\n",stderr:""};writeHome(home,adds);return{status:row.fetch.status,stdout:"",stderr:row.fetch.stderr??""};},
    async tryHold(){return{release:()=>{}};},pause:async()=>{},report:line=>{lines.push(line);}
   };
   let count:number|undefined,failure:unknown;try{count=await ensureCargoRegistryV1({manifest,home,language,offline:row.offline},port);}catch(error){failure=error;}
   const expand=(value:string)=>value.replaceAll("<manifest>",manifest).replaceAll("<root>",root);
   expect(calls,row.name).toEqual(row.calls.map(call=>call.map(expand)));
   expect(lines,row.name).toEqual(row.lines.map(line=>expand(line.split(" / ")[language==="en"?0:1]!)));
   expect(readFileSync(lock,"utf8"),row.name).toBe(before);
   if(row.result.fetched!==undefined){expect(failure,row.name).toBeUndefined();expect(count,row.name).toBe(row.result.fetched);}
   else if(row.result.cancelled){expect(failure,row.name).toBeInstanceOf(CargoLockRefusedV1);expect((failure as CargoLockRefusedV1).diagnostic.status,row.name).toBeNull();}
   else{expect(failure,row.name).toBeInstanceOf(CargoLockRefusedV1);const refused=failure as CargoLockRefusedV1;expect(refused.crate,row.name).toBe(row.result.crate??null);expect(refused.texts.en,row.name).toContain(row.result.marker![0]!);expect(refused.texts.de,row.name).toContain(row.result.marker![1]!);}
  }finally{rmSync(root,{recursive:true,force:true});rmSync(home,{recursive:true,force:true});}
 }
});
