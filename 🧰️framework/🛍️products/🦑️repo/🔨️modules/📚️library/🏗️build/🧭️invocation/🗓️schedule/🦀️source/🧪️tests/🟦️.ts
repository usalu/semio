import {expect,test} from "bun:test";
import Ajv from "ajv";
import {win32} from "node:path";
import {sha256} from "@noble/hashes/sha2.js";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {closeSync,lstatSync,mkdirSync,mkdtempSync,openSync,readFileSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {snapshotDigestV1} from "../../../../📸️snapshot/🟦️.ts";
import {requireTestToolV1} from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {cargoGeneratedStageTargetV1,cargoSourceIdentityV1} from "../🟦️.ts";
import {cargoFingerprintV1} from "../../🟦️.ts";
import fixture from "../🧫️fixtures/🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const hash=(value:string)=>createHash("sha256").update(value).digest("hex");
const graph={directories:new Map([["a","crates/a"],["b","crates/b"]]),byDirectory:new Map([["crates/a","a"],["crates/b","b"]]),dependencies:new Map([["a",["b"]],["b",[]]]),reverse:new Map(),workspaces:new Map([["a","Cargo.toml"],["b","Cargo.toml"]]),owners:new Map([["crates/a","a"],["crates/b","b"],["extra","b"],["extra/a","b"],["extra/ab","b"]])};
const setup=()=>{
 const root=mkdtempSync(join(tmpdir(),"cargo-source-")),entries:Record<string,[string,string]>={};
 for(const [path,value] of Object.entries(fixture.files)){const full=join(root,path);mkdirSync(dirname(full),{recursive:true});writeFileSync(full,value);entries[path]=["stat",hash(value)];}
 const digest=snapshotDigestV1(new Map(Object.entries(entries).map(([path,row])=>[path,row[1]])));
 const manifest=join(root,"manifest.json");writeFileSync(manifest,JSON.stringify({version:1,open:false,entries}));
 const fd=openSync(manifest,"r"),receipt={version:1 as const,digest,files:Object.keys(entries).length,copied:0,removed:0,rounds:1,consistent:true,seconds:0,liveRoot:root,snapshotRoot:root,mode:"root" as const};
 return{root,fd,receipt,entries,done:()=>{closeSync(fd);rmSync(root,{recursive:true,force:true});}};
};
const invoke=(world:ReturnType<typeof setup>,extra:Record<string,unknown>={})=>cargoSourceIdentityV1({root:world.root,cwd:world.root,args:["cargo","--","test","-p","a"],receipt:world.receipt,manifest:world.fd,graph,...extra});
test("portable Cargo source digest agrees with the independent Python oracle and its schema",()=>{
 const world=setup();
 try{
  const result=invoke(world),oracle=spawnSync(requireTestToolV1("python"),["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"../🧫️fixtures/🔣️.json")],{encoding:"utf8"});
  expect(oracle.status,oracle.stderr).toBe(0);
  expect(result.digest).toBe(oracle.stdout.trim());
  const rows=fixture.selected.toSorted((a,b)=>Buffer.compare(Buffer.from(a),Buffer.from(b))).map(path=>[path,Buffer.from(sha256(new TextEncoder().encode(fixture.files[path as keyof typeof fixture.files]))).toString("hex")]);
  expect(result.digest).toBe(Buffer.from(sha256(new TextEncoder().encode(JSON.stringify(rows)))).toString("hex"));
  expect(result.files).toBe(fixture.selected.length);
  expect(validateJsonSchemaSubset(schema as never,result,schema as never)).toEqual([]);
 }finally{world.done();}
});
test("source evidence refuses missing, changed, added, unreadable, linked and unheld inputs",()=>{
 for(const mode of ["missing","changed","added","unreadable","linked","unheld","digest","live"]){
  const world=setup();
  try{
   const target=join(world.root,"crates/a/src/lib.rs");
   if(mode==="missing")rmSync(target);
   if(mode==="changed")writeFileSync(target,"changed");
   if(mode==="added")writeFileSync(join(world.root,"crates/a/src/new.rs"),"new");
   const extra=mode==="unreadable"?{read:()=>{throw Error("unreadable");}}:mode==="linked"?{stat:(path:string)=>path===target?{...lstatSync(path),isSymbolicLink:()=>true}:lstatSync(path)}:mode==="unheld"?{manifest:-1}:mode==="digest"?{receipt:{...world.receipt,digest:"sha256:"+"0".repeat(64)}}:mode==="live"?{receipt:{...world.receipt,mode:"digest"}}:{};
   expect(()=>invoke(world,extra),mode).toThrow();
  }finally{world.done();}
 }
});

test("inferred mounts can be absent only when no held input exists",()=>{
 for(const row of fixture.mountCases){
  const world=setup();
  try{
   const owners=new Map(graph.owners);owners.set(row.mount,"b");
   if(row.mode==="held-descendant-missing"||row.mode==="required-package-missing")rmSync(join(world.root,row.mount),{recursive:true});
   if("file" in row&&typeof row.file==="string")rmSync(join(world.root,row.file));
   if(row.mode==="unheld-present"){mkdirSync(join(world.root,row.mount));writeFileSync(join(world.root,row.mount,"new.rs"),"unheld");}
   const stat=(path:string)=>{if(path===join(world.root,row.mount)){if(row.mode==="unreadable-inferred")throw Object.assign(Error("denied"),{code:"EACCES"});if(row.mode==="linked-inferred")return{...lstatSync(path),isSymbolicLink:()=>true};}return lstatSync(path);};
   const run=()=>invoke(world,{graph:{...graph,owners},stat});
   if(row.accept){const oracle=spawnSync(requireTestToolV1("python"),["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"../🧫️fixtures/🔣️.json")],{encoding:"utf8"});expect(oracle.status).toBe(0);expect(run().digest,row.mode).toBe(oracle.stdout.trim());}
   else expect(run,row.mode).toThrow();
  }finally{world.done();}
 }
});

test("linked input failure identifies its checkout-relative path",()=>{
 const world=setup();
 try{const target=join(world.root,"crates/a/src/lib.rs");expect(()=>invoke(world,{stat:(path:string)=>path===target?{...lstatSync(path),isSymbolicLink:()=>true}:lstatSync(path)})).toThrow("linked-cargo-source");}finally{world.done();}
});

test("only held policy-defined dependency binding stages project out",()=>{
 for(const row of fixture.stageCases){
  const world=setup();
  try{
   const path="extra/"+row.name,target=".cache/b/d/m/j/"+"a".repeat(20)+"/w/"+(row.mode==="bad-slot"?"03":"3")+"/node_modules",current=".cache/b/d/m/j/"+"b".repeat(20)+"/w/3/node_modules";
   try{symlinkSync(row.mode==="outside-root"?world.root+"-other/"+target:join(world.root,target),join(world.root,path));}catch(error){if(process.platform==="win32"&&["EPERM","EACCES"].includes((error as NodeJS.ErrnoException).code??""))continue;throw error;}
   if(row.mode!=="unheld-stage")world.entries[path]=["stat","link:@root/"+(row.mode==="changed-stage"?current:target)];
   if(row.mode==="missing-package"){delete world.entries["extra/package.json"];rmSync(join(world.root,"extra/package.json"));}
   world.receipt.files=Object.keys(world.entries).length;world.receipt.digest=snapshotDigestV1(new Map(Object.entries(world.entries).map(([name,value])=>[name,value[1]])));writeFileSync(join(world.root,"manifest.json"),JSON.stringify({version:1,open:false,entries:world.entries}));
   const run=()=>invoke(world,row.mode==="linked-ancestor"?{stat:(name:string)=>name===join(world.root,"extra")?{...lstatSync(name),isSymbolicLink:()=>true}:lstatSync(name)}:{});
   if(row.accept){const oracle=spawnSync(requireTestToolV1("python"),["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"../🧫️fixtures/🔣️.json")],{encoding:"utf8"});expect(oracle.status).toBe(0);expect(run().digest,row.mode).toBe(oracle.stdout.trim());}else expect(run,row.mode).toThrow();
  }finally{world.done();}
 }
});

test("stage schema and Windows target normalization agree with independent Ajv",()=>{
 const ajv=new Ajv({strict:false}),name=ajv.compile(schema.definitions.StageName),target=ajv.compile(schema.definitions.StageTarget);
 for(const row of fixture.stageCases)expect(name(row.name),row.mode).toBe(row.mode!=="wrong-name");
 for(const row of fixture.windowsTargets){expect(cargoGeneratedStageTargetV1(row.root,row.target,win32),row.target).toBe(row.accept);const relative=win32.relative(row.root,row.target).split(win32.sep).join("/");expect(target(relative),row.target).toBe(row.accept);}
 for(const row of fixture.windowsNamespace)expect(cargoGeneratedStageTargetV1(row.root,row.target,win32),row.target).toBe(row.accept);
});
test("a regular file with a stage-shaped name remains in the source identity",()=>{
 const world=setup();try{const path="extra/.0123456789a";writeFileSync(join(world.root,path),"source");world.entries[path]=["stat",hash("source")];world.receipt.files++;world.receipt.digest=snapshotDigestV1(new Map(Object.entries(world.entries).map(([name,value])=>[name,value[1]])));writeFileSync(join(world.root,"manifest.json"),JSON.stringify({version:1,open:false,entries:world.entries}));expect(invoke(world).files).toBe(fixture.selected.length+1);}finally{world.done();}
});

test("repeated held-source measurements ignore the shared descriptor cursor",()=>{
 const world=setup();try{
  const oracle=spawnSync(requireTestToolV1("python"),["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"../🧫️fixtures/🔣️.json")],{encoding:"utf8"});expect(oracle.status).toBe(0);
  expect(readFileSync(world.fd).length).toBeGreaterThan(0);expect(invoke(world).digest).toBe(oracle.stdout.trim());expect(invoke(world).digest).toBe(oracle.stdout.trim());
 }finally{world.done();}
});

test("Cargo identities inspect the owner table once for the reachable packages",async()=>{
 const world=setup(),owners=new Map(graph.owners);
 let scans=0;
 owners[Symbol.iterator]=()=>{scans++;return owners.entries();};
 const indexed={...graph,owners},args=["cargo","--","test","-p","a"],directories:string[]=[];
 try{
  const result=await cargoFingerprintV1(world.root,world.root,args,{},{
   graph:indexed,reader:{
    async *files(directory){directories.push(directory);yield {name:"marker.rs",digest:hash(directory)};},
    digest:async()=>undefined,
   },
  });
  expect(result).toMatch(/^[a-f0-9]{64}$/u);
  expect(directories).toEqual(["crates/a","crates/b","extra","extra/a","extra/ab"]);
  expect(scans).toBe(1);
  scans=0;
  const oracle=spawnSync(requireTestToolV1("python"),["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"../🧫️fixtures/🔣️.json")],{encoding:"utf8"});
  expect(oracle.status,oracle.stderr).toBe(0);
  expect(invoke(world,{graph:indexed}).digest).toBe(oracle.stdout.trim());
  expect(scans).toBe(1);
 }finally{world.done();}
});
