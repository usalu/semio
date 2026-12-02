import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {homedir,tmpdir} from "node:os";
import {join} from "node:path";
import {wrapRustcV1} from "../../📜️script.ts";
import {readLookupsV1} from "../../💾️store/🟦️.ts";

/** 🖼️ Contract: one unit gives one entry whichever way Cargo compiled it. A crate that is a member of the root workspace (Cargo runs the compiler in the workspace root) and the same crate as a path dependency of another workspace (the compiler runs in the package directory) get the same key and the same bytes, whatever the checkout root and whatever Cargo's own identity of the unit (`-C metadata`, `-C extra-filename`) is; Cargo finds its files under its own names, the dependency file in its own directory's spelling, and the metadata of a pipelined unit is there under Cargo's name before the announcement reaches Cargo.
 * @see ../../🧭️remap/🧪️tests/🖼️frame/🟦️.ts */
const scratch:string[]=[];
const directory=(label:string)=>{const path=realpathSync(mkdtempSync(join(tmpdir(),"h338-frame-"+label+"-")));scratch.push(path);return path;};
afterAll(()=>{if(!process.env.SEMIO_TEST_KEEP)for(const path of scratch)rmSync(path,{recursive:true,force:true});});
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
const sha=(path:string)=>createHash("sha256").update(readFileSync(path)).digest("hex");
const source="pub fn f(v:&[u32])->u32{v[5]+file!().len() as u32+line!()}\n";

type Shape="member"|"dependency";
type Unit={checkout:string;package:string;deps:string;cwd:string;source:string;argv:string[];environment:Record<string,string|undefined>;extra:string};
function unit(label:string,shape:Shape,cache:string,identity:string):Unit{
 const root=directory(label),checkout=join(root,"checkout"),pkg=join(checkout,"crates","pkg"),deps=join(root,"target","deps"),extra="-"+identity.padEnd(16,"0").slice(0,16);
 mkdirSync(pkg,{recursive:true});mkdirSync(deps,{recursive:true});writeFileSync(join(pkg,"lib.rs"),source);writeFileSync(join(pkg,"Cargo.toml"),"[package]\nname=\"pkg\"\n");
 const cwd=shape==="member"?checkout:pkg,named=shape==="member"?"crates/pkg/lib.rs":"lib.rs";
 const argv=["--crate-name","pkg","--edition=2021",named,"--error-format=json","--json=diagnostic-rendered-ansi,artifacts,future-incompat","--crate-type","lib","--emit=dep-info,metadata,link","-C","embed-bitcode=no","-C","debuginfo=1","-C","metadata="+identity.padEnd(16,"0").slice(0,16),"-C","extra-filename="+extra,"--out-dir",deps,"--remap-path-scope=object","--remap-path-prefix="+cwd+"=.","-L","dependency="+deps];
 const environment={...process.env,SEMIO_UNIT_CACHE_ROOT:cache,SEMIO_UNIT_CACHE_LANE:"d",SEMIO_UNIT_CACHE_INNER:JSON.stringify([rustc!]),SEMIO_UNIT_CACHE_TOOLCHAIN:spawnSync(rustc!,["-vV"],{encoding:"utf8"}).stdout,SEMIO_UNIT_CACHE_WORKSPACE_ROOT:checkout,CARGO_PKG_NAME:"pkg",CARGO_PKG_VERSION:"1.0.0",CARGO_MANIFEST_DIR:pkg,RUSTC_BOOTSTRAP:"1"} as Record<string,string|undefined>;
 delete environment.SEMIO_UNIT_CACHE_LANE_ROOT;
 return{checkout,package:pkg,deps,cwd,source:named,argv,environment,extra};
}
async function compile(u:Unit,seen:string[]=[]):Promise<number>{
 const write=process.stdout.write.bind(process.stdout),err=process.stderr.write.bind(process.stderr),origin=process.cwd();
 process.stdout.write=(()=>true) as typeof process.stdout.write;
 process.stderr.write=(((chunk:string|Uint8Array)=>{for(const line of String(chunk).split("\n"))if(line.includes("\"emit\":\"metadata\""))seen.push(existsSync(join(u.deps,"libpkg"+u.extra+".rmeta"))?"linked":"missing");return true;}) as unknown) as typeof process.stderr.write;
 process.chdir(u.cwd);
 try{return await wrapRustcV1(u.argv,u.environment,u.cwd);}finally{process.chdir(origin);process.stdout.write=write;process.stderr.write=err;}
}
const outputs=(u:Unit):Record<string,string>=>Object.fromEntries(readdirSync(u.deps).filter(name=>/^libpkg-.*\.(rlib|rmeta)$/u.test(name)&&!name.includes(u.extra)).map(name=>[name.replace(/^libpkg-[0-9a-f]+/u,"libpkg"),sha(join(u.deps,name))]));

real("a member of the root workspace and the same crate as a path dependency of another workspace: one key, one set of bytes, in two caches and two checkouts",async()=>{
 const first=unit("member","member","","aaaaaaaaaaaaaaaa"),second=unit("dependency","dependency","","bbbbbbbbbbbbbbbb");
 first.environment.SEMIO_UNIT_CACHE_ROOT=directory("cache-a");second.environment.SEMIO_UNIT_CACHE_ROOT=directory("cache-b");
 process.env.SEMIO_CAS_ROOT=directory("cas");
 expect(await compile(first)).toBe(0);expect(await compile(second)).toBe(0);
 const one=readLookupsV1(first.environment.SEMIO_UNIT_CACHE_ROOT!)[0]!,two=readLookupsV1(second.environment.SEMIO_UNIT_CACHE_ROOT!)[0]!;
 expect(one.outcome).toBe("miss");expect(two.outcome).toBe("miss");
 expect(two.key,"the same key").toBe(one.key);
 const left=outputs(first),right=outputs(second);
 expect(Object.keys(left).sort()).toEqual(["libpkg.rlib","libpkg.rmeta"]);
 expect(right,"the same bytes").toEqual(left);
});

real("the second workspace is served from the first one's entry and finds its files under its own names",async()=>{
 const cache=directory("cache-shared");process.env.SEMIO_CAS_ROOT=directory("cas");
 const first=unit("member2","member",cache,"cccccccccccccccc"),second=unit("dependency2","dependency",cache,"dddddddddddddddd");
 const early:string[]=[];
 expect(await compile(first,early)).toBe(0);
 expect(early,"the metadata is linked under Cargo's name before the announcement").toEqual(["linked"]);
 expect(await compile(second)).toBe(0);
 const rows=readLookupsV1(cache);
 expect(rows.map(row=>row.outcome)).toEqual(["miss","local-hit"]);expect(rows[1]!.key).toBe(rows[0]!.key);
 for(const suffix of["rlib","rmeta"])expect(existsSync(join(second.deps,"libpkg"+second.extra+"."+suffix)),suffix).toBe(true);
 const depInfo=readFileSync(join(second.deps,"pkg"+second.extra+".d"),"utf8");
 expect(depInfo,"spelled for the directory Cargo compiled in").toContain(" lib.rs");
 expect(depInfo).not.toContain("crates/pkg/lib.rs");
 expect(depInfo).not.toContain(first.extra);
 const firstInfo=readFileSync(join(first.deps,"pkg"+first.extra+".d"),"utf8");
 expect(firstInfo).toContain("crates/pkg/lib.rs");
 expect(sha(join(second.deps,"libpkg"+second.extra+".rlib"))).toBe(sha(join(first.deps,"libpkg"+first.extra+".rlib")));
});

real("a library is the same unit on machines with other macOS SDKs",async()=>{
 const cache=directory("cache-sdk");process.env.SEMIO_CAS_ROOT=directory("cas");
 const first=unit("sdk-a","member",cache,"eeeeeeeeeeeeeeee"),second=unit("sdk-b","member",cache,"ffffffffffffffff");
 first.environment.SDKROOT="/Applications/Xcode.app/SDKs/MacOSX15.4.sdk";second.environment.SDKROOT="/Library/Developer/CommandLineTools/SDKs/MacOSX26.2.sdk";
 expect(await compile(first)).toBe(0);expect(await compile(second)).toBe(0);
 const rows=readLookupsV1(cache);
 expect(rows.map(row=>row.outcome)).toEqual(["miss","local-hit"]);expect(rows[1]!.key).toBe(rows[0]!.key);
 expect(Object.keys(rows[0]!.components).some(name=>name==="env:SDKROOT")).toBe(false);
});
