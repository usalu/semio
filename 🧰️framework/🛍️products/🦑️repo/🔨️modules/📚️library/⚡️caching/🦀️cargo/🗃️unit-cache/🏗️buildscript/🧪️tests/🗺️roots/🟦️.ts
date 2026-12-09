/** 🗺️ Contract: a recorded run of a build script names the places it read and wrote (its declared files, its environment, its generated sources and its `cargo:` lines) by role and not by directory, so the one entry serves the same bytes in every checkout, task view and scratch overlay at any path, and a changed byte of a declared file or of the package, or a changed environment value, is still a miss. A binary output that names a checkout cannot be rewritten and makes the run uncacheable.
 * @see ./🔣️.json */
import {afterAll,beforeAll,expect,setDefaultTimeout,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {chmodSync,existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {homedir,tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {requireTestToolV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {UNIT_CACHE_POLICY_V1} from "../../../🔏️key/🟦️.ts";
import {FLEET_POLICY_V1,portableRootsV1,type PortableRootV1} from "../../../🛰️fleet/🪪️identity/🟦️.ts";
import {buildRunNeutralV1,buildRunRestoreV1,lookupBuildRunV1,publishBuildRunV1,readLookupsV1,restoreBuildRunV1} from "../../../💾️store/🟦️.ts";
import vectors from "./🔣️.json";

setDefaultTimeout(300000);

type Kind="cwd"|"workspace"|"cargoHome";
const tokens={...FLEET_POLICY_V1.tokens,out:UNIT_CACHE_POLICY_V1.key.outputToken,lane:UNIT_CACHE_POLICY_V1.key.laneToken} as Readonly<Record<string,string>>;
let base="";
beforeAll(()=>{base=realpathSync(mkdtempSync(join(tmpdir(),"run-roots-")));process.env.SEMIO_CAS_ROOT=join(base,"cas");});
afterAll(()=>{delete process.env.SEMIO_CAS_ROOT;rmSync(base,{recursive:true,force:true});});
const fill=(text:string,at:string=base)=>text.replaceAll("{B}",at);
const rootsOf=(rows:readonly {kind:string;path:string}[],at:string=base):PortableRootV1[]=>rows.map(row=>({path:fill(row.path,at),token:tokens[row.kind as Kind]!})).sort((left,right)=>right.path.length-left.path.length);

test("the fixture tokens are the authored tokens of the policies",()=>{
 for(const [kind,token] of Object.entries(vectors.tokens))expect(tokens[kind],kind).toBe(token);
});

test("every vector gives its stored text, and the run of another directory restores the original shape",()=>{
 for(const row of vectors.cases){
  const roots=rootsOf(row.roots),text=fill(row.text),expected=fill(row.neutral);
  expect(buildRunNeutralV1(text,fill(row.outDir),fill(row.laneRoot),[],roots),row.label).toBe(expected);
  expect(buildRunRestoreV1(expected,fill(row.outDir),fill(row.laneRoot),[],roots),row.label).toBe(text);
  const moved=rootsOf(row.roots,"/elsewhere/deeper");
  let shaped=expected;for(const [token,path] of [[tokens.out!,"/elsewhere/out"],[tokens.lane!,"/elsewhere/lane"],...moved.map(root=>[root.token,root.path] as const)])shaped=shaped.split(token).join(path);
  expect(buildRunRestoreV1(expected,"/elsewhere/out","/elsewhere/lane",[],moved),row.label).toBe(shaped);
 }
});

test("an independent Python model gives the same stored texts and refusals as the vectors",()=>{
 const run=spawnSync(requireTestToolV1("python"),["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json"),base],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const rows=run.stdout.trim().split("\n").map(line=>JSON.parse(line) as {label:string;neutral?:string;refused?:boolean});
 expect(rows.length).toBe(vectors.cases.length+vectors.binaries.length);
 vectors.cases.forEach((row,index)=>{expect(rows[index]!.neutral,row.label).toBe(fill(row.neutral));});
 vectors.binaries.forEach((row,index)=>{expect(rows[vectors.cases.length+index]!.refused,row.label).toBe(row.refused);});
});

test("without roots a run is stored as before",()=>{
 expect(buildRunNeutralV1("/a/b/out/x","/a/b/out",undefined,[])).toBe(tokens.out+"/x");
 expect(buildRunNeutralV1("/a/pkg/x","/a/b/out",undefined,[],undefined)).toBe("/a/pkg/x");
});

test("a binary output makes a run uncacheable exactly when it names the output directory, the lane or a checkout",()=>{
 for(const [index,row] of vectors.binaries.entries()){
  const out=fill(row.outDir),lane=fill(row.laneRoot),roots=rootsOf(row.roots),cwd=roots.find(root=>root.token===tokens.cwd)!.path,cache=join(base,"binary-cache-"+index);
  rmSync(out,{recursive:true,force:true});mkdirSync(out,{recursive:true});mkdirSync(cwd,{recursive:true});mkdirSync(cache,{recursive:true});
  writeFileSync(join(out,"blob.bin"),Buffer.concat([Buffer.from([0,1,2]),Buffer.from(fill(row.binary))]));
  const entry=publishBuildRunV1(cache,{key:"b".repeat(64),package:"p",cwd,laneRoot:lane,roots,directives:{files:[],variables:[]},environment:{CARGO_MANIFEST_DIR:cwd},outDir:out,stdout:"",stderr:"",stampDirectory:undefined});
  expect(entry===undefined,row.label).toBe(row.refused);
 }
});

const site=(name:string,input:Readonly<{data?:string;build?:string;beside?:boolean}>={})=>{
 const root=join(base,"sites",name),pkg=join(root,"pkg"),lane=join(base,input.beside===true?"sites":"lanes",(input.beside===true?"lane-":"")+name.replaceAll("/","-")),out=join(lane,"out");
 mkdirSync(join(pkg,"lib"),{recursive:true});mkdirSync(out,{recursive:true});
 writeFileSync(join(pkg,"build.rs"),input.build??"fn main(){}\n");writeFileSync(join(pkg,"data.txt"),input.data??"one\n");
 return {root,pkg,lane,out,roots:portableRootsV1({cwd:pkg,workspace:root,hints:[pkg]})};
};
type Site=ReturnType<typeof site>;
const streamOf=(at:Site)=>`cargo:rerun-if-changed=${at.pkg}/data.txt\ncargo:rerun-if-changed=build.rs\ncargo:rustc-env=SRC=${at.pkg}/src\ncargo:rustc-link-search=native=${at.pkg}/lib\n`;
const sourceOf=(at:Site)=>`pub const M:&str="${at.pkg}";\n`;
const environmentOf=(at:Site,flag="")=>({CARGO_MANIFEST_DIR:at.pkg,S2_FLAG:flag});
const declared=(at:Site)=>({files:["build.rs",join(at.pkg,"data.txt")],variables:["S2_FLAG"]});
const serve=(cache:string,at:Site,flag="")=>lookupBuildRunV1(cache,"r".repeat(64),{cwd:at.pkg,laneRoot:at.lane,roots:at.roots,environment:environmentOf(at,flag),stampDirectory:undefined});

test("a run recorded in one checkout is served in a checkout at another path, names that checkout, and a changed byte, a changed package file or a changed environment value is a miss",()=>{
 const cache=join(base,"run-cache");mkdirSync(cache,{recursive:true});
 const a=site("a"),b=site("b/deeper/still"),c=site("c",{data:"two\n"}),d=site("d",{build:"fn main(){/*edited*/}\n"});
 writeFileSync(join(a.out,"gen.rs"),sourceOf(a));writeFileSync(join(a.out,"blob.bin"),new Uint8Array([0,255,1,254]));
 const entry=publishBuildRunV1(cache,{key:"r".repeat(64),package:"p",cwd:a.pkg,laneRoot:a.lane,roots:a.roots,directives:declared(a),environment:environmentOf(a),outDir:a.out,stdout:streamOf(a),stderr:"warning: "+a.pkg+"/build.rs\n",stampDirectory:undefined});
 expect(entry).toBeDefined();
 expect(JSON.stringify(entry).includes(a.root),"the entry names no directory of the checkout that ran it").toBe(false);
 expect(entry!.facts.map(row=>row.path).sort()).toEqual([".","build.rs",tokens.cwd+"/data.txt"].sort());
 rmSync(a.root,{recursive:true,force:true});
 const hit=serve(cache,b);expect(hit,"equal bytes at another path, the first checkout gone").toBeDefined();
 const messages=restoreBuildRunV1(cache,hit!,{outDir:b.out,laneRoot:b.lane,roots:b.roots});
 expect(readFileSync(join(b.out,"gen.rs"),"utf8")).toBe(sourceOf(b));
 expect(readFileSync(join(b.out,"blob.bin"))).toEqual(Buffer.from([0,255,1,254]));
 expect(messages.stdout).toBe(streamOf(b));expect(messages.stderr).toBe("warning: "+b.pkg+"/build.rs\n");
 expect(serve(cache,c),"one changed byte of a declared file").toBeUndefined();
 expect(serve(cache,d),"one changed byte of the package").toBeUndefined();
 expect(serve(cache,b,"changed"),"a changed environment value").toBeUndefined();
});

test("a checkout in the directory that holds the lanes is no other lane",()=>{
 const cache=join(base,"beside-cache");mkdirSync(cache,{recursive:true});
 const a=site("co-a",{beside:true}),b=site("co-b",{beside:true});
 writeFileSync(join(a.out,"gen.rs"),sourceOf(a));
 expect(publishBuildRunV1(cache,{key:"r".repeat(64),package:"p",cwd:a.pkg,laneRoot:a.lane,roots:a.roots,directives:declared(a),environment:environmentOf(a),outDir:a.out,stdout:streamOf(a),stderr:"",stampDirectory:undefined}),"the stream names a directory beside the lanes").toBeDefined();
 const hit=serve(cache,b);expect(hit).toBeDefined();
 expect(restoreBuildRunV1(cache,hit!,{outDir:b.out,laneRoot:b.lane,roots:b.roots}).stdout).toBe(streamOf(b));
});

const channel=(()=>{for(const root of [process.env.SEMIO_TEST_CHECKOUT,process.cwd()]){if(root===undefined)continue;try{const value=/^channel\s*=\s*"([^"]+)"/mu.exec(readFileSync(join(root,"rust-toolchain.toml"),"utf8"))?.[1];if(value!==undefined)return value;}catch{}}return undefined;})();
const toolchains=join(process.env.RUSTUP_HOME??join(homedir(),".rustup"),"toolchains");
const installed=(()=>{try{return channel===undefined?undefined:readdirSync(toolchains).find(name=>name.startsWith(channel+"-"));}catch{return undefined;}})();
const compiler=process.env.SEMIO_TEST_RUSTC??(installed===undefined?undefined:join(toolchains,installed,"bin",process.platform==="win32"?"rustc.exe":"rustc"));
const cargo=compiler===undefined?undefined:join(dirname(compiler),process.platform==="win32"?"cargo.exe":"cargo");
const found=(directory:string):string[]=>readdirSync(directory,{withFileTypes:true}).flatMap(entry=>entry.isDirectory()?found(join(directory,entry.name)):entry.name==="gen.rs"?[join(directory,entry.name)]:[]);
const workspace=(at:string,data:string)=>{
 const files:Record<string,string>={
  "Cargo.toml":'[workspace]\nresolver = "2"\nmembers = ["mid","leaf"]\n',
  "mid/Cargo.toml":'[package]\nname="mmid"\nversion="0.1.0"\nedition="2021"\nbuild="build.rs"\n',
  "mid/data.txt":data,
  "mid/build.rs":'fn main(){\n let out=std::env::var("OUT_DIR").unwrap();\n let m=std::env::var("CARGO_MANIFEST_DIR").unwrap();\n let flag=std::env::var("S2_FLAG").unwrap_or_default();\n std::fs::write(format!("{out}/gen.rs"),format!("pub const G:u8=7;pub const M:&str={:?};pub const F:&str={:?};",m,flag)).unwrap();\n std::fs::write(format!("{out}/blob.bin"),[0u8,1,2,3]).unwrap();\n println!("cargo:rerun-if-changed={}/data.txt",m);\n println!("cargo:rerun-if-changed=build.rs");\n println!("cargo:rerun-if-env-changed=S2_FLAG");\n println!("cargo:rustc-env=S2_SRC={}/src",m);\n println!("cargo:rustc-link-search=native={}/lib",m);\n}\n',
  "mid/lib/.keep":"",
  "mid/src/lib.rs":'include!(concat!(env!("OUT_DIR"),"/gen.rs"));\npub fn mid()->u8{G}\n',
  "leaf/Cargo.toml":'[package]\nname="mleaf"\nversion="0.1.0"\nedition="2021"\n[dependencies]\nmmid={path="../mid"}\n',
  "leaf/src/main.rs":'fn main(){println!("{}",mmid::mid());}\n',
 };
 for(const [name,text] of Object.entries(files)){mkdirSync(dirname(join(at,name)),{recursive:true});writeFileSync(join(at,name),text);}
};
(compiler!==undefined&&cargo!==undefined&&existsSync(compiler)&&existsSync(cargo)&&process.platform!=="win32"?test:test.skip)("real Cargo runs a build script once for one checkout and serves it to a checkout at another path, and reruns it when a declared file or the environment changes",()=>{
 const cache=join(base,"cargo-cache"),wrapper=join(base,"wrapper.sh"),script=join(import.meta.dir,"..","..","..","📜️script.ts"),version=spawnSync(compiler!,["-vV"],{encoding:"utf8"}).stdout;
 writeFileSync(wrapper,`#!/bin/sh\nexec '${process.execPath}' '${script}' "$@"\n`);chmodSync(wrapper,0o755);
 const build=(name:string,data:string,flag:string)=>{
  const at=join(base,"cargo",name),lane=join(base,"cargo-lanes",name.replaceAll("/","-"));
  workspace(at,data);mkdirSync(lane,{recursive:true});
  const run=spawnSync(cargo!,["build","--quiet"],{cwd:at,encoding:"utf8",env:{...process.env,PATH:dirname(compiler!)+":"+(process.env.PATH??""),RUSTC:compiler!,RUSTFLAGS:"",RUSTC_WRAPPER:wrapper,CARGO_TARGET_DIR:join(lane,"t"),CARGO_BUILD_BUILD_DIR:join(lane,"b"),SEMIO_UNIT_CACHE_ROOT:cache,SEMIO_UNIT_CACHE_LANE:"test",SEMIO_UNIT_CACHE_LANE_ROOT:lane,SEMIO_UNIT_CACHE_WORKSPACE_ROOT:at,SEMIO_UNIT_CACHE_INNER:JSON.stringify([compiler]),SEMIO_UNIT_CACHE_TOOLCHAIN:version,SEMIO_UNIT_CACHE_SLOTS:"0",SEMIO_OFFLOAD:"never",SEMIO_CAS_ROOT:join(base,"cargo-cas"),SEMIO_UNIT_CACHE_BUILD_SCRIPTS:"on",S2_FLAG:flag}});
  expect(run.status,run.stderr).toBe(0);
  const generated=found(join(lane,"b")).find(path=>path.includes("mmid"));
  return {at,text:generated===undefined?"":readFileSync(generated,"utf8")};
 };
 const outcomes:string[]=[],one=build("r1","one\n",""),two=build("r2/deeper","one\n","");
 const runs=()=>readLookupsV1(cache).filter(row=>row.crate==="build-script-run:mmid").map(row=>row.outcome);
 outcomes.push(...runs());
 expect(outcomes).toEqual(["miss","local-hit"]);
 expect(one.text.includes(join(one.at,"mid"))).toBe(true);
 expect(two.text.includes(join(two.at,"mid")),"the second checkout names its own directory").toBe(true);
 expect(two.text.includes(one.at),"the second checkout names no other checkout").toBe(false);
 build("r3","two\n","");build("r4","one\n","changed");
 expect(runs()).toEqual(["miss","local-hit","miss","miss"]);
});
