import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {homedir,tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {requireTestToolV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {wrapRustcV1} from "../../📜️script.ts";
import {readLookupsV1} from "../../💾️store/🟦️.ts";
import {nativeSessionChainEnvironmentV1,nativeSessionChainV1,type NativeChainRequestV1} from "../🟦️.ts";
import corpus from "./🔣️.json";

/** 🔗️ Contract: the environment of the native Cargo session routes every compiler call through the unit cache exactly as the TS session does (one assembly, the variables the oracle writes down from the specification), and two leaves that share a dependency closure serve every shared unit of the second leaf from the cache, whatever the Cargo hash and the depth of the leaf. */
const scratch:string[]=[];
const directory=(label:string)=>{const path=realpathSync(mkdtempSync(join(tmpdir(),"nc-"+label+"-")));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

test("the production assembly and the Python oracle give the block of every corpus case",()=>{
 const run=spawnSync(requireTestToolV1("python"),["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("./🔣️.json",import.meta.url))],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const verdicts=JSON.parse(run.stdout) as Record<string,string>[];
 for(const[index,row]of corpus.cases.entries()){
  const request=row.request as NativeChainRequestV1,wrapped=(wrapper:string)=>(input:any)=>{expect(input.features).toEqual({buildScripts:true,brokerReplay:"unsupported"});return nativeSessionChainEnvironmentV1(wrapper,request,input.environment);};
  const produced=nativeSessionChainV1(request,row.environment,wrapped(row.wrapper) as never);
  expect(produced,row.id+" production").toEqual(blockOfV1(row.expect));
  expect(verdicts[index],row.id+" oracle").toEqual(blockOfV1(row.expect));
 }
});

test("a refusal to seal a wrapper leaves the session uncached and never half-wired",()=>{
 const request=corpus.cases[0]!.request as NativeChainRequestV1,refused=()=>({RUSTC_WRAPPER:"",SEMIO_UNIT_CACHE:"off",SEMIO_UNIT_CACHE_REFUSAL:"no wrapper"});
 expect(nativeSessionChainV1(request,{},refused as never)).toEqual({RUSTC_WRAPPER:"",SEMIO_UNIT_CACHE:"off",SEMIO_UNIT_CACHE_REFUSAL:"no wrapper"});
});

/** 🧱️ The environment block a vector expects, as the strings it sets. */
const blockOfV1=(block:object):Record<string,string>=>Object.fromEntries(Object.entries(block).flatMap(([name,value])=>typeof value==="string"?[[name,value]]:[]));

test("the blocks of two leaves differ in nothing but the lane",()=>{
 const [first,second]=[corpus.cases[0]!,corpus.cases[3]!],left=blockOfV1(first.expect),right=blockOfV1(second.expect),difference=Object.keys(left).filter(name=>left[name]!==right[name]).sort();
 expect(difference).toEqual(["SEMIO_UNIT_CACHE_LANE","SEMIO_UNIT_CACHE_LANE_ROOT"]);
});

function findRustc():string|undefined{
 if(process.env.SEMIO_TEST_RUSTC)return process.env.SEMIO_TEST_RUSTC;
 for(const root of[process.env.SEMIO_TEST_CHECKOUT,"/Users/ueli/Documents/semio"]){
  if(root===undefined)continue;
  try{
   const channel=/^channel\s*=\s*"([^"]+)"/mu.exec(readFileSync(join(root,"rust-toolchain.toml"),"utf8"))?.[1],base=join(process.env.RUSTUP_HOME??join(homedir(),".rustup"),"toolchains"),name=readdirSync(base).find(entry=>entry.startsWith(channel+"-"));
   if(name!==undefined&&existsSync(join(base,name,"bin","rustc")))return join(base,name,"bin","rustc");
  }catch{}
 }
 return undefined;
}
const rustc=findRustc(),real=rustc===undefined?test.skip:test;

type Leaf=Readonly<{name:string;home:string;lane:string;laneRoot:string;depth:string;hash:string}>;

async function compile(root:string,cacheRoot:string,leaf:Leaf,crate:string,source:string,dependencies:readonly string[]):Promise<UnitOutcome>{
 const manifest=join(root,leaf.depth,crate),out=join(root,"target",leaf.name,"deps");
 mkdirSync(join(manifest,"src"),{recursive:true});writeFileSync(join(manifest,"src","lib.rs"),source);mkdirSync(out,{recursive:true});mkdirSync(leaf.laneRoot,{recursive:true});
 const block=nativeSessionChainEnvironmentV1(join(cacheRoot,"bin","unused"),{cacheRoot,lane:leaf.lane,laneRoot:leaf.laneRoot,scheduler:rustc!,compiler:rustc!,toolchain:"nc-test",focus:[],slots:2,workspaceRoot:root},{SEMIO_UNIT_CACHE_REMOTE:"off"});
 const environment={...process.env,...block,HOME:leaf.home,SEMIO_UNIT_CACHE_INNER:JSON.stringify([rustc!]),CARGO_PKG_NAME:crate,CARGO_PKG_VERSION:"1.0.0",CARGO_MANIFEST_DIR:manifest,PWD:root,RUSTC_BOOTSTRAP:"1"} as Record<string,string|undefined>;
 delete environment.SEMIO_MACHINE_STATE_DIRECTORY;mkdirSync(cacheRoot,{recursive:true});process.env.SEMIO_CAS_ROOT=join(root,"cas");
 const argv=["--crate-name",crate,"--edition=2021",join(manifest,"src","lib.rs"),"--error-format=json","--json=diagnostic-rendered-ansi,artifacts,future-incompat","--crate-type","lib","--emit=dep-info,metadata,link","-C","embed-bitcode=no","-C","metadata="+leaf.hash,"-C","extra-filename=-"+leaf.hash,"--out-dir",out,"-L","dependency="+out,"--remap-path-prefix="+root+"=.",...dependencies.flatMap(name=>["--extern",name+"="+join(out,"lib"+name+"-"+leaf.hash+".rmeta")])];
 const before=readLookupsV1(cacheRoot).length,write=process.stdout.write.bind(process.stdout),err=process.stderr.write.bind(process.stderr);
 process.stdout.write=(()=>true) as typeof process.stdout.write;process.stderr.write=(()=>true) as typeof process.stderr.write;
 const origin=process.cwd();process.chdir(root);
 try{expect(await wrapRustcV1(argv,environment,root),crate).toBe(0);}finally{process.chdir(origin);process.stdout.write=write;process.stderr.write=err;}
 return readLookupsV1(cacheRoot).slice(before).find(row=>row.crate===crate)?.outcome;
}
type UnitOutcome="local-hit"|"fleet-hit"|"miss"|"unanswered"|"silent"|undefined;

real("two leaves that share a dependency closure: the second leaf hits every shared unit, whatever its Cargo hash and depth, and misses only its own crate",async()=>{
 const root=directory("leaves"),cacheRoot=join(root,".cache","b","r","m","u");
 const leaves:Leaf[]=[{name:"one",home:join(root,"h1"),lane:"n1",laneRoot:join(cacheRoot,"l","n1"),depth:"deps",hash:"a1b2c3d4e5f60718"},{name:"two",home:join(root,"h2"),lane:"n2",laneRoot:join(cacheRoot,"l","n2"),depth:"deps",hash:"0f1e2d3c4b5a6978"}];
 const shared=[["base","pub fn base(x: u32) -> u32 { x + 1 }\n",[]],["mid","pub fn mid(x: u32) -> u32 { base::base(x) * 2 }\n",["base"]]] as const;
 const outcomes:Record<string,UnitOutcome[]>={};
 for(const leaf of leaves){
  const row:UnitOutcome[]=[];
  for(const[crate,source,dependencies]of shared)row.push(await compile(root,cacheRoot,leaf,crate,source,dependencies));
  row.push(await compile(root,cacheRoot,leaf,"leaf_"+leaf.name,"pub fn own(x: u32) -> u32 { mid::mid(x) + "+(leaf.name==="one"?1:2)+" }\n",["mid"]));
  outcomes[leaf.name]=row;
 }
 expect(outcomes.one,"the first leaf compiles everything").toEqual(["miss","miss","miss"]);
 expect(outcomes.two,"the second leaf serves every shared unit and compiles its own crate").toEqual(["local-hit","local-hit","miss"]);
},900000);
