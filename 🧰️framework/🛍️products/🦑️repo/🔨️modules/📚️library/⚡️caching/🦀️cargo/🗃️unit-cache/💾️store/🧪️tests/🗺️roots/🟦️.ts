/** 🗺️ Contract: an entry of the unit cache names the places a unit read (its dependency files, the environment it observed, its dependency file and its messages) by role and not by directory, so the one entry serves the unit in every checkout, task view and retained snapshot whose input bytes are equal, and a changed input byte is still a miss. */
import {afterAll,beforeAll,expect,setDefaultTimeout,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {homedir,tmpdir} from "node:os";
import {join,resolve} from "node:path";
import {requireTestToolV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {FLEET_POLICY_V1,portableRootsV1,type PortableRootV1} from "../../../🛰️fleet/🪪️identity/🟦️.ts";
import {localEntryV1,lookupUnitV1,publishUnitV1,readLookupsV1,restoreUnitV1,rootsLocalV1,rootsNeutralV1} from "../../🟦️.ts";
import {wrapRustcV1} from "../../../📜️script.ts";
import vectors from "./🔣️.json";

setDefaultTimeout(120000);

const tokens=FLEET_POLICY_V1.tokens as Readonly<Record<string,string>>;
const rootsOf=(rows:readonly {kind:string;path:string}[]):PortableRootV1[]=>rows.map(row=>({path:row.path,token:tokens[row.kind]!})).sort((left,right)=>right.path.length-left.path.length);
let base="";
beforeAll(()=>{base=realpathSync(mkdtempSync(join(tmpdir(),"unit-roots-")));});
afterAll(()=>{rmSync(base,{recursive:true,force:true});});

test("the fixture tokens are the authored tokens of the fleet policy",()=>{
 for(const [kind,token] of Object.entries(vectors.tokens))expect(tokens[kind],kind).toBe(token);
});

test("every vector gives its neutral text and the checkout of another directory restores the original shape",()=>{
 for(const row of vectors.cases){
  const roots=rootsOf(row.roots);
  expect(rootsNeutralV1(row.text,roots),row.label).toBe(row.neutral);
  const moved=roots.map(root=>({path:"/elsewhere/deeper"+root.path,token:root.token}));
  let expected=row.neutral;for(const root of moved)expected=expected.split(root.token).join(root.path);
  expect(rootsLocalV1(row.neutral,moved),row.label).toBe(expected);
  expect(rootsLocalV1(row.neutral,roots),row.label).toBe(row.text);
 }
});

test("an independent Python model gives the same neutral texts as the vectors",()=>{
 const run=spawnSync(requireTestToolV1("python"),["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const rows=run.stdout.trim().split("\n").map(line=>JSON.parse(line) as {label:string;neutral:string});
 expect(rows.length).toBe(vectors.cases.length);
 rows.forEach((row,index)=>{expect(row.neutral,row.label).toBe(vectors.cases[index]!.neutral);});
});

test("without roots nothing changes",()=>{
 expect(rootsNeutralV1("/a/b",undefined)).toBe("/a/b");
 expect(rootsLocalV1("@@semio-cwd@@/b",undefined)).toBe("@@semio-cwd@@/b");
});

const checkout=(name:string,data:string)=>{
 const root=join(base,name),pkg=join(root,"pkg"),out=join(root,"out");
 mkdirSync(join(pkg,"src"),{recursive:true});mkdirSync(out,{recursive:true});
 writeFileSync(join(pkg,"src","lib.rs"),"pub const D:&str=include_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"),\"/data.txt\"));\n");
 writeFileSync(join(pkg,"data.txt"),data);
 const roots=portableRootsV1({cwd:pkg,workspace:root,hints:[pkg]});
 return {root,pkg,out,roots};
};
const dependencyFile=(pkg:string,out:string)=>`${out}/libp-1.rlib: ${pkg}/src/lib.rs ${pkg}/data.txt\n\n${pkg}/src/lib.rs:\n${pkg}/data.txt:\n# env-dep:CARGO_MANIFEST_DIR=${pkg}\n`;

test("an entry published in one checkout is served in another and a changed byte is a miss",()=>{
 const cache=join(base,"cache");mkdirSync(cache,{recursive:true});process.env.SEMIO_CAS_ROOT=join(base,"host");
 const a=checkout("a","one\n"),b=checkout("b/deeper/still","one\n"),c=checkout("c","two\n");
 const files=(site:ReturnType<typeof checkout>)=>{writeFileSync(join(site.out,"libp-1.rlib"),"rlib-bytes");writeFileSync(join(site.out,"p-1.d"),dependencyFile(site.pkg,site.out));return [join(site.out,"libp-1.rlib"),join(site.out,"p-1.d")];};
 const entry=publishUnitV1(cache,{key:"c".repeat(64),crate:"p",cwd:a.pkg,outDir:a.out,laneRoot:undefined,roots:a.roots,outputs:files(a),stdout:"",stderr:"warning: "+a.pkg+"/src/lib.rs",stampDirectory:undefined});
 expect(entry).toBeDefined();
 const stored=JSON.stringify(entry);
 expect(stored.includes(a.root),"the entry names no directory of the checkout that compiled it").toBe(false);
 expect(entry!.environment).toEqual([{name:"CARGO_MANIFEST_DIR",value:tokens.cwd!}]);
 for(const row of entry!.dependencies)expect(row.path.startsWith(tokens.cwd!)||row.path==="src/lib.rs"||!row.path.startsWith("/"),row.path).toBe(true);
 const serve=(site:ReturnType<typeof checkout>)=>lookupUnitV1(cache,"c".repeat(64),{cwd:site.pkg,laneRoot:undefined,roots:site.roots,environment:{CARGO_MANIFEST_DIR:site.pkg},stampDirectory:undefined});
 expect(serve(a)).toBeDefined();
 const hit=serve(b);expect(hit,"equal bytes in another directory").toBeDefined();
 expect(serve(c),"one changed byte of the included file").toBeUndefined();
 const messages=restoreUnitV1(cache,hit!,{outDir:b.out,laneRoot:undefined,roots:b.roots,stampDirectory:undefined});
 const restored=readFileSync(join(b.out,"p-1.d"),"utf8");
 expect(restored).toBe(dependencyFile(b.pkg,b.out));
 expect(restored.includes(a.root)).toBe(false);
 expect(messages.stderr).toBe("warning: "+b.pkg+"/src/lib.rs");
 const local=localEntryV1(hit!,b.roots);
 expect(local.environment).toEqual([{name:"CARGO_MANIFEST_DIR",value:b.pkg}]);
 expect(local.dependencies.some(row=>row.path===b.pkg+"/data.txt")).toBe(true);
 expect(lookupUnitV1(cache,"c".repeat(64),{cwd:b.pkg,laneRoot:undefined,roots:b.roots,environment:{CARGO_MANIFEST_DIR:b.pkg+"-other"},stampDirectory:undefined}),"a changed environment value").toBeUndefined();
});

const channel=(()=>{for(const root of [process.env.SEMIO_TEST_CHECKOUT,process.cwd()]){if(root===undefined)continue;try{const value=/^channel\s*=\s*"([^"]+)"/mu.exec(readFileSync(join(root,"rust-toolchain.toml"),"utf8"))?.[1];if(value!==undefined)return value;}catch{}}return undefined;})();
const toolchains=join(process.env.RUSTUP_HOME??join(homedir(),".rustup"),"toolchains");
const installed=(()=>{try{return channel===undefined?undefined:readdirSync(toolchains).find(name=>name.startsWith(channel+"-"));}catch{return undefined;}})();
const compiler=process.env.SEMIO_TEST_RUSTC??(installed===undefined?undefined:join(toolchains,installed,"bin",process.platform==="win32"?"rustc.exe":"rustc"));
(compiler!==undefined&&existsSync(compiler)?test:test.skip)("real rustc restores a unit that reads its own directory in a second checkout, and recompiles when one byte of it changes",async()=>{
 const cache=join(base,"rustc-cache"),version=spawnSync(compiler!,["-vV"],{encoding:"utf8"}).stdout,previous=process.env.SEMIO_CAS_ROOT;
 const oldOut=process.stdout.write,oldErr=process.stderr.write;
 try{
  process.env.SEMIO_CAS_ROOT=join(base,"rustc-cas");process.stdout.write=(()=>true) as typeof process.stdout.write;process.stderr.write=(()=>true) as typeof process.stderr.write;
  const sites=[["r1","one\n"],["r2/deeper","one\n"],["r3","two\n"]] as const,outcomes:string[]=[];
  for(const [name,data] of sites){
   const site=checkout(name,data),output=join(site.root,"output");mkdirSync(output,{recursive:true});
   const environment={...process.env,SEMIO_UNIT_CACHE_ROOT:cache,SEMIO_UNIT_CACHE_LANE:"test",SEMIO_UNIT_CACHE_WORKSPACE_ROOT:site.root,SEMIO_UNIT_CACHE_INNER:JSON.stringify([compiler]),SEMIO_UNIT_CACHE_TOOLCHAIN:version,SEMIO_UNIT_CACHE_SLOTS:"0",SEMIO_OFFLOAD:"never",CARGO_MANIFEST_DIR:site.pkg,CARGO_PKG_NAME:"p",CARGO_PKG_VERSION:"1.0.0",RUSTC_BOOTSTRAP:"1"};
   const args=["--crate-name","p","--edition=2021","src/lib.rs","--error-format=json","--json=artifacts","--crate-type","lib","--emit=dep-info,metadata,link","-C","embed-bitcode=no","-C","metadata=12345678","-C","extra-filename=-12345678","--out-dir",output,"--remap-path-prefix="+site.pkg+"=."];
   expect(await wrapRustcV1(args,environment,site.pkg)).toBe(0);
   outcomes.push(readLookupsV1(cache).at(-1)!.outcome);
   const depInfo=readFileSync(join(output,"p-12345678.d"),"utf8");
   expect(depInfo.split(/(?<!\\) |\n/u).some(path=>resolve(site.pkg,path)===join(site.pkg,"data.txt")),name+" names its own data file").toBe(true);
   for(const other of sites)if(other[0]!==name)expect(depInfo.includes(join(base,other[0])),name+" names no other checkout").toBe(false);
  }
  expect(outcomes).toEqual(["miss","local-hit","miss"]);
 }finally{process.stdout.write=oldOut;process.stderr.write=oldErr;if(previous===undefined)delete process.env.SEMIO_CAS_ROOT;else process.env.SEMIO_CAS_ROOT=previous;}
});
