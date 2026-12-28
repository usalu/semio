import {afterAll,describe,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {chmodSync,existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {homedir,tmpdir} from "node:os";
import {dirname,join} from "node:path";
import vectors from "./🔣️.json" with {type:"json"};
import * as fleetWrapper from "../../📜️script.ts";
import * as localWrapper from "../../📜️core.ts";
import {readLookupsV1} from "../../💾️store/🟦️.ts";
import {outputContractLineV1} from "../../🔏️key/🟦️.ts";

/** 🙈️ Contract: a unit gives the same key and the same bytes whether or not the compiler can read the source of the dependency whose macro it expands, in every checkout and cache; a changed input still changes the key; and outputs of an earlier output contract in a lane are compiled again.
 * @see ../../🧭️remap/🧪️tests/🫙️neutral/🟦️.ts */
const scratch:string[]=[],directory=(label:string)=>{const path=realpathSync(mkdtempSync(join(tmpdir(),"unreadable-"+label+"-")));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
function findRustc():string|undefined{
 if(process.env.SEMIO_TEST_RUSTC)return process.env.SEMIO_TEST_RUSTC;
 try{
  const channel=/^channel\s*=\s*"([^"]+)"/mu.exec(readFileSync(join(import.meta.dir,"../../../../../../../../../../rust-toolchain.toml"),"utf8"))?.[1],base=join(process.env.RUSTUP_HOME??join(homedir(),".rustup"),"toolchains"),name=readdirSync(base).find(entry=>entry.startsWith(channel+"-"));
  return name===undefined?undefined:join(base,name,"bin","rustc");
 }catch{return undefined;}
}
const rustc=findRustc(),real=rustc===undefined||!existsSync(rustc)?test.skip:test;
const version=rustc===undefined?"":spawnSync(rustc,["-vV"],{encoding:"utf8"}).stdout;
type Change=Readonly<{insideCheckout?:boolean;hideUpstream?:boolean;linkedCache?:boolean;upstreamSuffix?:string;downstreamSuffix?:string;generatedSuffix?:string;arguments?:readonly string[];environment?:Readonly<Record<string,string>>}>;
type Built=Readonly<{key:string;hashes:Record<string,string>;depInfo:string}>;

async function build(wrap:typeof fleetWrapper.wrapRustcV1,change:Change):Promise<Built>{
 const root=directory("unit"),checkout=join(root,"checkout"),deps=join(root,"target","deps"),cache=change.insideCheckout?join(checkout,".cache","u"):join(root,"cache");
 for(const name of["up","down"])mkdirSync(join(checkout,"crates",name),{recursive:true});
 if(change.linkedCache){mkdirSync(join(root,"cache-place"));symlinkSync(join(root,"cache-place"),cache,process.platform==="win32"?"junction":"dir");}
 mkdirSync(deps,{recursive:true});process.env.SEMIO_CAS_ROOT=join(root,"cas");
 writeFileSync(join(checkout,"crates/up/lib.rs"),vectors.upstream+(change.upstreamSuffix??""));writeFileSync(join(checkout,"crates/down/lib.rs"),vectors.downstream+(change.downstreamSuffix??""));
 const generated=join(root,"target","build","down-"+createHash("sha256").update(root).digest("hex").slice(0,16),"out");mkdirSync(generated,{recursive:true});writeFileSync(join(generated,"generated.rs"),vectors.generated+(change.generatedSuffix??""));
 const unit=async(name:string,extra:readonly string[],more:Readonly<Record<string,string>>):Promise<void>=>{
  const suffix="-"+createHash("sha256").update(root+name).digest("hex").slice(0,16),manifest=join(checkout,"crates",name);
  writeFileSync(join(manifest,"Cargo.toml"),`[package]\nname="${name}"\n`);
  const argv=["--crate-name",name,"--edition=2021",`crates/${name}/lib.rs`,"--error-format=json","--json=artifacts","--crate-type","lib","--emit=dep-info,metadata,link","-C","embed-bitcode=no","-C","debuginfo=1","-C","metadata="+suffix.slice(1),"-C","extra-filename="+suffix,"--out-dir",deps,"--remap-path-scope=object","--remap-path-prefix="+checkout+"=.","-L","dependency="+deps,...extra];
  const environment={...process.env,SEMIO_UNIT_CACHE_ROOT:cache,SEMIO_UNIT_CACHE_LANE:"d",SEMIO_UNIT_CACHE_INNER:JSON.stringify([rustc!]),SEMIO_UNIT_CACHE_TOOLCHAIN:version,SEMIO_UNIT_CACHE_WORKSPACE_ROOT:checkout,CARGO_PKG_NAME:name,CARGO_PKG_VERSION:"1.0.0",CARGO_MANIFEST_DIR:manifest,RUSTC_BOOTSTRAP:"1",...more} as Record<string,string|undefined>;
  delete environment.SEMIO_UNIT_CACHE_LANE_ROOT;delete environment.SEMIO_REMOTE_CACHE_ENDPOINT;
  const out=process.stdout.write,error=process.stderr.write,origin=process.cwd(),said:string[]=[];
  process.stdout.write=(()=>true) as typeof process.stdout.write;process.stderr.write=((chunk:string|Uint8Array)=>{said.push(String(chunk));return true;}) as typeof process.stderr.write;process.chdir(checkout);
  let status:number;try{status=await wrap(argv,environment,checkout);}finally{process.chdir(origin);process.stdout.write=out;process.stderr.write=error;}
  expect(status,said.join("")).toBe(0);
 };
 await unit("up",[],{});
 const upstream=readdirSync(deps).find(name=>/^libup-.*\.rmeta$/u.test(name))!;
 if(change.hideUpstream)rmSync(join(checkout,"crates/up/lib.rs"));
 await unit("down",["--extern","up="+join(deps,upstream),...change.arguments??[]],{OUT_DIR:generated,...change.environment});
 const files=readdirSync(deps),hashes=Object.fromEntries(files.filter(name=>/^lib(?:up|down)-.*\.(?:rmeta|rlib)$/u.test(name)).map(name=>[name.replace(/-[0-9a-f]+/u,""),createHash("sha256").update(readFileSync(join(deps,name))).digest("hex")]));
 const info=files.find(name=>/^down-.*\.d$/u.test(name))!;
 return{key:readLookupsV1(cache).at(-1)!.key,hashes,depInfo:readFileSync(join(deps,info),"utf8")};
}

for(const [mode,wrapper] of [["fleet",fleetWrapper],["local",localWrapper]] as const)describe(mode+" wrapper",()=>{
 let first:Promise<Built>|undefined;const reference=()=>first??=build(wrapper.wrapRustcV1 as typeof fleetWrapper.wrapRustcV1,{});
 for(const row of vectors.sameUnit)real("same key and bytes: "+row.label,async()=>{
  const left=await reference(),right=await build(wrapper.wrapRustcV1 as typeof fleetWrapper.wrapRustcV1,row);
  expect(Object.keys(left.hashes).sort()).toEqual(["libdown.rlib","libdown.rmeta","libup.rlib","libup.rmeta"]);
  expect(right.key).toBe(left.key);expect(right.hashes).toEqual(left.hashes);
  expect(right.depInfo,"the crate root as Cargo spells it").toContain(" crates/down/lib.rs");
 },30000);
 for(const row of vectors.otherUnit)real("another key: "+row.label,async()=>{
  expect((await build(wrapper.wrapRustcV1 as typeof fleetWrapper.wrapRustcV1,row as Change)).key).not.toBe((await reference()).key);
 },30000);
});

real("the version answer names the contract, and Cargo compiles the outputs of an earlier contract again",()=>{
 const root=directory("lane"),cargo=join(dirname(rustc!),"cargo");
 for(const [path,text] of [["Cargo.toml","[package]\nname=\"one\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"],["src/lib.rs","pub fn f(){}\n"]] as const){mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);}
 const compiled=(name:string,line:string):boolean=>{
  const wrapper=join(root,name);writeFileSync(wrapper,`#!/bin/sh\nif [ "$2" = "-vV" ];then "$@";echo '${line.trim()}';else exec "$@";fi\n`);chmodSync(wrapper,0o755);
  const run=spawnSync(cargo,["build","--offline"],{cwd:root,encoding:"utf8",env:{...process.env,RUSTC:rustc!,RUSTC_WRAPPER:wrapper,CARGO_TARGET_DIR:join(root,"t"),CARGO_HOME:join(root,"home")}});
  expect(run.status,run.stderr).toBe(0);return run.stderr.includes("Compiling one");
 };
 const now=outputContractLineV1();
 expect(compiled("a","semio-output-contract: 0")).toBe(true);
 expect(compiled("b","semio-output-contract: 0"),"another wrapper of the same contract keeps the lane").toBe(false);
 expect(compiled("c",now),"a wrapper of another contract does not").toBe(true);
 expect(compiled("c",now)).toBe(false);
},60000);

for(const [mode,script] of [["fleet","📜️script.ts"],["local","📜️local.ts"]] as const)real(mode+" wrapper adds the contract line to the version answer only",()=>{
 const run=(argument:string)=>spawnSync(process.execPath,[join(import.meta.dir,"../..",script),rustc!,argument],{encoding:"utf8",env:{...process.env,SEMIO_UNIT_CACHE_ROOT:directory("probe"),SEMIO_UNIT_CACHE_LANE:"d",SEMIO_UNIT_CACHE_INNER:JSON.stringify([rustc!]),...mode==="local"?{SEMIO_UNIT_CACHE_REMOTE:"off"}:{}}});
 expect(run("-vV").stderr).toBe("");
 expect(run("-vV").stdout).toBe(version+outputContractLineV1());
 expect(run("--version").stdout).not.toContain("semio-output-contract");
},30000);
