/** 🗺️ Contract: a unit is compiled in the frame of the checkout that holds it, whether or not the launcher declared that checkout, so the one crate in two checkouts at two places (a seal, a task view, a scratch overlay, a second clone) is the same cache entry. */
import {afterAll,beforeAll,expect,setDefaultTimeout,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {homedir,tmpdir} from "node:os";
import {join} from "node:path";
import {requireTestToolV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {readLookupsV1} from "../../../💾️store/🟦️.ts";
import {wrapRustcV1} from "../../../📜️script.ts";
import {frameRootV1} from "../../🟦️.ts";
import vectors from "./🔣️.json";

setDefaultTimeout(120000);

type Row=(typeof vectors.cases)[number];
const rootOf=(row:Row)=>frameRootV1(row.declared??undefined,row.cwd,row.manifest??undefined,path=>row.markers.some(marker=>path===marker+"/.cargo/config.toml"||path===marker+"/Cargo.toml"));

test("every vector gives its frame root (TypeScript model)",()=>{
 for(const row of vectors.cases)expect(rootOf(row)??null,row.label).toBe(row.root);
});

test("an independent Python model gives the same roots as the vectors",()=>{
 const run=spawnSync(requireTestToolV1("python"),["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const rows=run.stdout.trim().split("\n").map(line=>JSON.parse(line) as {label:string;root:string|null});
 expect(rows.length).toBe(vectors.cases.length);
 rows.forEach((row,index)=>{expect(row.root,row.label).toBe(vectors.cases[index]!.root);});
});

let base="";
beforeAll(()=>{base=realpathSync(mkdtempSync(join(tmpdir(),"unit-frame-")));});
afterAll(()=>{rmSync(base,{recursive:true,force:true});});

const channel=(()=>{for(const root of [process.env.SEMIO_TEST_CHECKOUT,process.cwd()]){if(root===undefined)continue;try{const value=/^channel\s*=\s*"([^"]+)"/mu.exec(readFileSync(join(root,"rust-toolchain.toml"),"utf8"))?.[1];if(value!==undefined)return value;}catch{}}return undefined;})();
const toolchains=join(process.env.RUSTUP_HOME??join(homedir(),".rustup"),"toolchains");
const installed=(()=>{try{return channel===undefined?undefined:readdirSync(toolchains).find(name=>name.startsWith(channel+"-"));}catch{return undefined;}})();
const compiler=process.env.SEMIO_TEST_RUSTC??(installed===undefined?undefined:join(toolchains,installed,"bin",process.platform==="win32"?"rustc.exe":"rustc"));
(compiler!==undefined&&existsSync(compiler)?test:test.skip)("real rustc shares a path dependency between a declared checkout and an undeclared one, and recompiles when one byte changes",async()=>{
 const cache=join(base,"cache"),version=spawnSync(compiler!,["-vV"],{encoding:"utf8"}).stdout,previous=process.env.SEMIO_CAS_ROOT;
 const oldOut=process.stdout.write,oldErr=process.stderr.write,home=process.cwd();
 try{
  process.env.SEMIO_CAS_ROOT=join(base,"cas");process.stdout.write=(()=>true) as typeof process.stdout.write;process.stderr.write=(()=>true) as typeof process.stderr.write;
  const sites=[{name:"declared",declare:true,body:"1"},{name:"views/other/place",declare:false,body:"1"},{name:"third",declare:false,body:"2"}],outcomes:string[]=[],remaps:string[]=[];
  for(const site of sites){
   const root=join(base,site.name),pkg=join(root,"crates","pkg"),output=join(root,"output");
   mkdirSync(join(pkg,"src"),{recursive:true});mkdirSync(join(root,".cargo"),{recursive:true});mkdirSync(output,{recursive:true});
   writeFileSync(join(root,".cargo","config.toml"),"");writeFileSync(join(root,"Cargo.toml"),"[workspace]\nmembers=[]\n");
   writeFileSync(join(pkg,"Cargo.toml"),"[package]\nname=\"pkg\"\nversion=\"1.0.0\"\n");writeFileSync(join(pkg,"src","lib.rs"),`pub fn value()->u8{${site.body}}\n`);
   const environment={...process.env,SEMIO_UNIT_CACHE_ROOT:cache,SEMIO_UNIT_CACHE_LANE:"test",SEMIO_UNIT_CACHE_WORKSPACE_ROOT:site.declare?root:join(base,"unrelated"),SEMIO_UNIT_CACHE_INNER:JSON.stringify([compiler]),SEMIO_UNIT_CACHE_TOOLCHAIN:version,SEMIO_UNIT_CACHE_SLOTS:"0",SEMIO_OFFLOAD:"never",SEMIO_UNIT_CACHE_TRACE_KEYS:"1",CARGO_MANIFEST_DIR:pkg,CARGO_PKG_NAME:"pkg",CARGO_PKG_VERSION:"1.0.0",RUSTC_BOOTSTRAP:"1"};
   const args=["--crate-name","pkg","--edition=2021","src/lib.rs","--error-format=json","--json=artifacts","--crate-type","lib","--emit=dep-info,metadata,link","-C","embed-bitcode=no","-C","metadata=12345678","-C","extra-filename=-12345678","--out-dir",output,"--remap-path-prefix="+pkg+"=pkg-1.0.0"];
   process.chdir(pkg);
   expect(await wrapRustcV1(args,environment,pkg)).toBe(0);
   const row=readLookupsV1(cache).at(-1)!;outcomes.push(row.outcome);remaps.push(((row as {trace?:{args:string[]}}).trace?.args??[]).filter(argument=>argument.startsWith("--remap-path-prefix=@@")).join(" "));
  }
  expect(outcomes).toEqual(["miss","local-hit","miss"]);
  expect(new Set(remaps).size,remaps.join(" | ")).toBe(1);
 }finally{process.chdir(home);process.stdout.write=oldOut;process.stderr.write=oldErr;if(previous===undefined)delete process.env.SEMIO_CAS_ROOT;else process.env.SEMIO_CAS_ROOT=previous;}
});
