/** 🦀️ Contract: the compiler itself shows what the canonical request shape may fold: `-C strip` on an rlib changes no byte of the rlib or its metadata, and `lto=off` (at opt-level 0 or with one codegen unit) give the very same object code (only the crate hash of the metadata names the flag, which is why every request compiles the one canonical command line), and a crate root spelled absolute records `./lib.rs` where the member's relative spelling records `lib.rs`; a binary with debug information differs with and without `strip`, which is why linked units keep it.
 * @see ../🟦️.ts */
import {afterAll,beforeAll,expect,setDefaultTimeout,test} from "bun:test";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {canonicalLtoArgumentsV1,canonicalSourceSpellingArgumentsV1,canonicalStripArgumentsV1} from "../../🟦️.ts";

setDefaultTimeout(240000);
const SOURCE="pub trait T{fn f(&self)->u64;}\npub struct S<const N:usize>(pub [u64;N]);\nimpl<const N:usize> T for S<N>{fn f(&self)->u64{self.0.iter().map(|x|x.wrapping_mul(31).rotate_left(3)).sum()}}\npub fn g(x:u64)->u64{S([x;4]).f()+S([x;9]).f()}\n#[inline(never)] pub fn h(v:&[u64])->u64{if v.is_empty(){panic!(\"empty\")}v.iter().fold(7,|a,b|a^b.wrapping_add(a<<5))}\n";
const MAIN="fn main(){println!(\"{}\",c::g(std::env::args().count() as u64)+c::h(&[1,2,3]));}\n";
const hash=(...paths:string[]):string=>createHash("sha256").update(Buffer.concat(paths.map(path=>readFileSync(path)))).digest("hex");
const pinned=(():NodeJS.ProcessEnv=>{for(let directory=import.meta.dir;;directory=dirname(directory)){const file=join(directory,"rust-toolchain.toml");if(existsSync(file)){const channel=/^channel\s*=\s*"([^"]+)"/mu.exec(readFileSync(file,"utf8"))?.[1];return channel===undefined?process.env:{...process.env,RUSTUP_TOOLCHAIN:channel};}if(dirname(directory)===directory)return process.env;}})();
const available=spawnSync("rustc",["-vV"],{encoding:"utf8",env:pinned}).status===0;
let root="";
beforeAll(()=>{root=realpathSync(mkdtempSync(join(tmpdir(),"unit-canon-")));writeFileSync(join(root,"lib.rs"),SOURCE);writeFileSync(join(root,"main.rs"),MAIN);});
afterAll(()=>{if(root!=="")rmSync(root,{recursive:true,force:true});});

type Kind="rlib"|"obj"|"bin";
const compile=(name:string,kind:Kind,codegen:readonly string[],source:string="lib.rs"):string=>{
 const out=join(root,"out-"+name);mkdirSync(out,{recursive:true});
 const common=["--edition=2024","--crate-name",kind==="bin"?"main":"c","--remap-path-prefix="+root+"=.","--remap-path-scope=all","--out-dir",out,"-C","metadata=m","-C","extra-filename=-m",...codegen.flatMap(flag=>["-C",flag])];
 const args=kind==="bin"?[...common,"main.rs","--crate-type","bin","--emit=link","--extern","c="+join(root,"out-library","libc-m.rlib"),"-L","dependency="+join(root,"out-library")]:[...common,source,"--crate-type","rlib","--emit="+(kind==="obj"?"obj":"dep-info,metadata,link")];
 const run=spawnSync("rustc",args,{cwd:root,encoding:"utf8",env:pinned});
 expect(run.status,run.stderr).toBe(0);
 return kind==="rlib"?hash(join(out,"libc-m.rlib"),join(out,"libc-m.rmeta")):kind==="obj"?hash(...readdirSync(out).filter(file=>file.endsWith(".o")).sort().map(file=>join(out,file))):hash(join(out,process.platform==="win32"?"main-m.exe":"main-m"));
};

test.skipIf(!available)("strip on an rlib changes no byte of the rlib or its metadata, with or without debug information",()=>{
 const base=["embed-bitcode=no","codegen-units=256"];
 for(const [name,extra] of [["debuginfo","strip=debuginfo"],["symbols","strip=symbols"],["debug2-debuginfo","debuginfo=2,strip=debuginfo"],["debug2-symbols","debuginfo=2,strip=symbols"]] as const){
  const flags=[...base,...extra.split(",")],plain=flags.filter(flag=>!flag.startsWith("strip=")),given=["--crate-type","rlib","--out-dir","o",...flags.flatMap(flag=>["-C",flag])];
  expect(canonicalStripArgumentsV1(given),name).toEqual(["--crate-type","rlib","--out-dir","o",...plain.flatMap(flag=>["-C",flag])]);
  expect(compile("strip-"+name,"rlib",flags),name).toBe(compile("plain-"+name,"rlib",plain));
 }
});

test.skipIf(!available)("lto=off at opt-level 0 or with one codegen unit gives the object code of a command line without it",()=>{
 for(const [name,flags] of [["opt0",["embed-bitcode=no","codegen-units=256"]],["opt0-debug",["embed-bitcode=no","codegen-units=256","debuginfo=2"]],["single",["opt-level=3","codegen-units=1","embed-bitcode=no"]]] as const){
  const given=["--crate-type","rlib","--out-dir","o",...flags.flatMap(flag=>["-C",flag])],canonical=canonicalLtoArgumentsV1(given);
  expect(canonical.includes("lto=off"),name+": the rule applies").toBe(true);
  expect(compile("lto-"+name,"obj",["lto=off",...flags]),name).toBe(compile("nolto-"+name,"obj",flags));
 }
});

test.skipIf(!available)("a crate root spelled absolute is recorded as ./lib.rs where the member's relative spelling records lib.rs, so the rule gives every unit the member's name",()=>{
 const flags=["embed-bitcode=no","codegen-units=1"],recorded=(name:string,source:string):string=>{compile(name,"obj",flags,source);const out=join(root,"out-"+name);return readdirSync(out).filter(file=>file.endsWith(".o")).map(file=>readFileSync(join(out,file)).toString("latin1")).join("");};
 const canonical=canonicalSourceSpellingArgumentsV1(["--crate-name","c",join(root,"lib.rs"),"--out-dir","o"],root,root);
 expect(canonical).toEqual(["--crate-name","c","lib.rs","--out-dir","o"]);
 expect(recorded("source-absolute",join(root,"lib.rs")).includes("./lib.rs")).toBe(true);
 const member=recorded("source-member","lib.rs");
 expect(member.includes("./lib.rs")).toBe(false);
 expect(compile("source-canonical","obj",flags,canonical[2]!)).toBe(compile("source-member-again","obj",flags,"lib.rs"));
});

test.skipIf(!available||process.platform==="win32")("a binary with debug information is a different file with and without strip=debuginfo, which is why linked units keep the flag",()=>{
 compile("library","rlib",["embed-bitcode=no","codegen-units=256"]);
 expect(compile("bin-stripped","bin",["debuginfo=2","strip=debuginfo","codegen-units=256"])).not.toBe(compile("bin-kept","bin",["debuginfo=2","codegen-units=256"]));
 expect(canonicalStripArgumentsV1(["--crate-type","bin","--out-dir","o","-C","strip=debuginfo"])).toContain("strip=debuginfo");
});
