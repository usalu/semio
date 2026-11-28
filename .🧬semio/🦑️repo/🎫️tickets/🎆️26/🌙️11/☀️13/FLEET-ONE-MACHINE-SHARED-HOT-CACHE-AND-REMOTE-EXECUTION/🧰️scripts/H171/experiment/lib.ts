import {spawnSync} from "node:child_process";
import {copyFileSync,existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {homedir,tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {createHash} from "node:crypto";

export type Profile={id:string;lib:string[];libA:string[];bin:string[];note:string};
const dev=["-C","opt-level=0","-C","debuginfo=2","-C","embed-bitcode=no","-C","codegen-units=256"];
const rel=["-C","opt-level=3","-C","debuginfo=0","-C","embed-bitcode=no","-C","codegen-units=16"];
export const PROFILES:Record<string,Profile>={
 d1:{id:"d1",lib:[...dev,"-Zshare-generics=yes"],libA:[...dev,"-Zshare-generics=yes"],bin:[...dev,"-Zshare-generics=yes"],note:"dev, opt0, share-generics=yes (default)"},
 d2:{id:"d2",lib:[...dev,"-Zshare-generics=no"],libA:[...dev,"-Zshare-generics=no"],bin:[...dev,"-Zshare-generics=no"],note:"dev, opt0, share-generics=no"},
 m3:{id:"m3",lib:[...dev,"-Zshare-generics=no"],libA:[...rel,"-Zshare-generics=no"],bin:[...dev,"-Zshare-generics=no"],note:"dev with the low crate at opt3 (as semio-framework-value), share-generics=no"},
 r3:{id:"r3",lib:[...rel],libA:[...rel],bin:[...rel],note:"release-like opt3, default share-generics"},
 rs:{id:"rs",lib:["-C","opt-level=s","-C","debuginfo=0","-C","embed-bitcode=no","-C","codegen-units=16"],libA:["-C","opt-level=s","-C","debuginfo=0","-C","embed-bitcode=no","-C","codegen-units=16"],bin:["-C","opt-level=s","-C","debuginfo=0","-C","embed-bitcode=no"],note:"release-like opt-level=s (wasm release), default share-generics (=yes)"},
 l3:{id:"l3",lib:["-C","opt-level=3","-C","debuginfo=0","-C","embed-bitcode=yes","-C","codegen-units=16"],libA:["-C","opt-level=3","-C","debuginfo=0","-C","embed-bitcode=yes","-C","codegen-units=16"],bin:["-C","opt-level=3","-C","lto=fat","-C","debuginfo=0"],note:"release with fat LTO at the link unit, bitcode embedded in rlibs"},
};

const sha=(value:string|Uint8Array)=>createHash("sha256").update(value).digest("hex");
const short=(value:string|Uint8Array)=>sha(value).slice(0,10);
const scratch:string[]=[];
export const cleanup=()=>{if(!process.env.SEMIO_TEST_KEEP)for(const path of scratch)rmSync(path,{recursive:true,force:true});};
const directory=(label:string)=>{const path=realpathSync(mkdtempSync(join(tmpdir(),"h171-"+label+"-")));scratch.push(path);return path;};

export function findRoot():string{
 for(const root of [process.env.SEMIO_TEST_CHECKOUT,process.cwd(),"/Users/ueli/Documents/semio"])if(root&&existsSync(join(root,"rust-toolchain.toml")))return root;
 throw Error("no checkout");
}
export function findRustc():string{
 if(process.env.SEMIO_TEST_RUSTC)return process.env.SEMIO_TEST_RUSTC;
 const root=findRoot(),channel=/^channel\s*=\s*"([^"]+)"/mu.exec(readFileSync(join(root,"rust-toolchain.toml"),"utf8"))![1]!;
 const toolchains=join(process.env.RUSTUP_HOME??join(homedir(),".rustup"),"toolchains"),name=readdirSync(toolchains).find(entry=>entry.startsWith(channel+"-"))!;
 return join(toolchains,name,"bin","rustc");
}
const rustc=findRustc();
const environment={...process.env,RUSTC_BOOTSTRAP:"1",RUSTC_WRAPPER:"",RUSTC_WORKSPACE_WRAPPER:"",RUSTC_ICE:"0",CARGO_ENCODED_RUSTFLAGS:""} as NodeJS.ProcessEnv;
export const toolchainVersion=()=>spawnSync(rustc,["-vV"],{encoding:"utf8",env:environment}).stdout.split("\n").slice(0,3).join(" | ");
const run=(args:string[],cwd:string)=>spawnSync(rustc,args,{cwd,encoding:"utf8",env:environment,maxBuffer:1<<26});
const rlibOf=(w:World,name:string)=>join(w.deps,"lib"+name+"-"+name+".rlib");
const rmetaOf=(w:World,name:string)=>join(w.deps,"lib"+name+"-"+name+".rmeta");
export type World={root:string;deps:string};
export const world=(label:string):World=>{const root=directory(label),deps=join(root,"deps");mkdirSync(deps,{recursive:true});return{root,deps};};

export function ls(path:string):{svh:string;deps:[string,string][]}|undefined{
 const result=spawnSync(rustc,["-Z","ls=root",path],{encoding:"utf8",env:environment});if(result.status!==0)return undefined;
 const own=/^hash ([0-9a-f]{32}) stable_crate_id/mu.exec(result.stdout);if(own===null)return undefined;
 return{svh:own[1]!,deps:[...result.stdout.matchAll(/^\d+ (\S+) hash ([0-9a-f]{32}) host_hash/gmu)].map(m=>[m[1]!,m[2]!] as [string,string])};
}
const svhBytes=(hex:string)=>Buffer.from(hex,"hex").reverse();
export function normalizedMetadataDigest(path:string):string{
 if(!existsSync(path))return"missing";const bytes=Buffer.from(readFileSync(path)),listing=ls(path);if(listing===undefined)return"unreadable";
 for(const hash of [listing.svh,...listing.deps.map(row=>row[1])]){const needle=svhBytes(hash);let at=0;while((at=bytes.indexOf(needle,at))>=0){bytes.fill(0,at,at+16);at+=16;}}
 return short(bytes);
}
const digestOf=(path:string)=>existsSync(path)?short(readFileSync(path)):"missing";

export function buildLib(w:World,name:string,source:string,externs:string[],flags:string[]):{ok:boolean;err:string}{
 const args=["--edition","2021","--crate-name",name,"--crate-type","lib","--emit","dep-info,metadata,link","-Zembed-metadata=no","-C","metadata="+name,"-C","extra-filename=-"+name,"--out-dir",w.deps,"-L","dependency="+w.deps,"--cap-lints","allow",...externs.flatMap(e=>["--extern",e+"="+rlibOf(w,e),"--extern",e+"="+rmetaOf(w,e)]),...flags,source];
 const result=run(args,dirname(source));
 return{ok:result.status===0,err:result.status===0?"":(/error[^\n]*/u.exec(result.stderr)?.[0]??result.stderr).slice(0,140)};
}
export function buildBin(w:World,source:string,externs:string[],flags:string[]):{ok:boolean;err:string;out:string;stdout:string}{
 const out=join(w.root,"main-bin");rmSync(out,{force:true});
 const args=["--edition","2021","--crate-name","main","-Zembed-metadata=no","-L","dependency="+w.deps,"--cap-lints","allow",...externs.flatMap(e=>["--extern",e+"="+rlibOf(w,e),"--extern",e+"="+rmetaOf(w,e)]),...flags,"-o",out,source];
 const result=run(args,dirname(source));
 if(result.status!==0)return{ok:false,err:(/Undefined symbols[\s\S]{0,260}/u.exec(result.stderr)?.[0]??/error[^\n]*/u.exec(result.stderr)?.[0]??result.stderr).replace(/\s+/gu," ").slice(0,300),out,stdout:""};
 const executed=spawnSync(out,[],{encoding:"utf8"});
 return{ok:executed.status===0,err:executed.status===0?"":"run:"+executed.status+" "+executed.stderr.slice(0,100),out,stdout:executed.stdout.trim()};
}

export function rebase(w:World,names:string[]):{ok:boolean;detail:string}{
 for(const name of names){
  const path=rmetaOf(w,name),listing=ls(path);if(listing===undefined)return{ok:false,detail:"no listing "+name};
  const bytes=Buffer.from(readFileSync(path)),found:[number,Buffer][]=[];
  for(const [id,then] of listing.deps){
   const file=join(w.deps,"lib"+id+".rmeta");if(!existsSync(file))continue;
   const now=ls(file)?.svh;if(now===undefined)return{ok:false,detail:"no listing "+id};
   if(now===then)continue;
   const needle=svhBytes(then),first=bytes.indexOf(needle);
   if(first<0||bytes.indexOf(needle,first+1)>=0)return{ok:false,detail:"hash of "+id+" not exactly once in "+name};
   found.push([first,svhBytes(now)]);
  }
  for(const [at,replacement] of found)replacement.copy(bytes,at);
  writeFileSync(path,bytes);
 }
 return{ok:true,detail:""};
}

export function rlibDiff(oldPath:string,newPath:string):string{
 const extract=(path:string)=>{const dir=directory("ar");copyFileSync(path,join(dir,"x.rlib"));spawnSync("ar",["x","x.rlib"],{cwd:dir});return dir;};
 const a=extract(oldPath),b=extract(newPath),names=readdirSync(a).filter(n=>n!=="x.rlib"&&n!=="__.SYMDEF"&&n!=="__.SYMDEF SORTED"),out:string[]=[];
 for(const name of names){
  if(!existsSync(join(b,name))){out.push(name+": only-old");continue;}
  const x=readFileSync(join(a,name)),y=readFileSync(join(b,name));
  if(x.equals(y))continue;
  let n=0,first=-1;const len=Math.min(x.length,y.length);for(let i=0;i<len;i++)if(x[i]!==y[i]){n++;if(first<0)first=i;}
  const ctx=(buf:Buffer)=>buf.subarray(Math.max(0,first-20),first+20).toString("latin1").replace(/[^\x20-\x7e]/gu,".");
  out.push(name.slice(0,40)+": sizes "+x.length+"/"+y.length+" diffbytes "+n+" at "+first+" ["+ctx(x)+"] vs ["+ctx(y)+"]");
 }
 return out.length===0?"members equal":out.join(" ;; ");
}
export type Crate={name:string;source:string;externs:string[];low?:boolean};
export type Variant={id:string;kind:string;edit:(files:Record<string,string>)=>Record<string,string>|undefined;note:string};
export type Row=Record<string,unknown>;
export type Hooks={masks:Record<string,(texts:Record<string,string>)=>string>;archive:(bytes:Uint8Array)=>{digest:string|undefined;names:readonly string[]|undefined}};

export function measure(profile:Profile,crates:Crate[],mainSource:string,base:Record<string,string>,variant:Variant|undefined,writeSources:(texts:Record<string,string>)=>void,flagsOf:(crate:Crate)=>string[],hooks:Hooks|undefined):Row{
 const texts=variant===undefined?base:variant.edit(base);
 const row:Row={profile:profile.id,variant:variant?.id??"control",kind:variant?.kind??"control"};
 if(texts===undefined){row.error="edit does not apply";return row;}
 const oldWorld=world("old"),newWorld=world("new"),reuse=world("reuse");
 writeSources(base);
 const lowName=crates.find(crate=>crate.low)!.name,rest=crates.filter(crate=>!crate.low);
 const oldBuild:Record<string,{ok:boolean;err:string}>={};
 for(const crate of crates)oldBuild[crate.name]=buildLib(oldWorld,crate.name,crate.source,crate.externs,flagsOf(crate));
 const oldBin=buildBin(oldWorld,mainSource,crates.map(c=>c.name),profile.bin);
 if(!Object.values(oldBuild).every(x=>x.ok)||!oldBin.ok){row.error="base does not build: "+JSON.stringify(oldBuild)+oldBin.err;return row;}
 writeSources(texts);
 const newBuild:Record<string,{ok:boolean;err:string}>={};
 for(const crate of crates)newBuild[crate.name]=buildLib(newWorld,crate.name,crate.source,crate.externs,flagsOf(crate));
 const freshOk=Object.values(newBuild).every(x=>x.ok);
 row.fresh=freshOk?"ok":"error:"+Object.entries(newBuild).filter(([,x])=>!x.ok).map(([n,x])=>n+": "+x.err).join(" ; ");
 const low=(w:World)=>({raw:digestOf(rmetaOf(w,lowName)),norm:normalizedMetadataDigest(rmetaOf(w,lowName)),rlib:digestOf(rlibOf(w,lowName))});
 const lo=low(oldWorld),ln=low(newWorld);
 row.lowRmetaRawChanged=lo.raw!==ln.raw;row.lowRmetaNormChanged=lo.norm!==ln.norm;row.lowRlibChanged=lo.rlib!==ln.rlib;
 if(hooks!==undefined&&existsSync(rlibOf(newWorld,lowName))){for(const [label,mask] of Object.entries(hooks.masks))row["mask_"+label]=mask(base)!==mask(texts);
  const archiveOld=hooks.archive(readFileSync(rlibOf(oldWorld,lowName))),archiveNew=hooks.archive(readFileSync(rlibOf(newWorld,lowName)));
  row.exportsChanged=archiveOld.digest!==archiveNew.digest;row.exportsParsed=archiveOld.digest!==undefined;
  if(process.platform==="darwin"){const nm=(w:World)=>new Set([["nm"],["xcrun","nm"],["/usr/bin/nm"]].map(cmd=>spawnSync(cmd[0]!,[...cmd.slice(1),"-g",rlibOf(w,lowName)],{encoding:"utf8"}).stdout).find(out=>out.length>0)?.split("\n")??[].filter(l=>/^[0-9a-f]{8,16} [TtDdSsBbAa] /u.test(l)).map(l=>l.trim().split(" ").pop()!.replace(/^_/u,"")));const mine=new Set((archiveNew.names??[]).map(n=>n.replace(/^_/u,""))),theirs=nm(newWorld);row.parserEqualsNm=mine.size===theirs.size&&[...mine].every(n=>theirs.has(n));row.symbolCount=mine.size;}
 }
 if(!freshOk)return row;
 const dependents:Record<string,string>={};
 const rlibNorm=(w:World,name:string)=>{const bytes=Buffer.from(readFileSync(rlibOf(w,name))),svh=ls(rmetaOf(w,name))?.svh;if(svh!==undefined){const needle=svhBytes(svh);let at=0;while((at=bytes.indexOf(needle,at))>=0){bytes.fill(0,at,at+16);at+=16;}}return short(bytes);};
 for(const crate of rest)dependents[crate.name]=(digestOf(rlibOf(oldWorld,crate.name))!==digestOf(rlibOf(newWorld,crate.name))?"rlib+":"rlib=")+(rlibNorm(oldWorld,crate.name)!==rlibNorm(newWorld,crate.name)?"norm+":"norm=")+(normalizedMetadataDigest(rmetaOf(oldWorld,crate.name))!==normalizedMetadataDigest(rmetaOf(newWorld,crate.name))?"meta+":"meta=");
 row.dependents=dependents;
 if(rest.length>0&&dependents[rest[0]!.name]!.startsWith("rlib+")&&["a1","b1","Ra"].includes(String(row.variant)))row.rlibDiff=rlibDiff(rlibOf(oldWorld,rest[0]!.name),rlibOf(newWorld,rest[0]!.name)).slice(0,600);
 const freshBin=buildBin(newWorld,mainSource,crates.map(c=>c.name),profile.bin);
 row.freshRun=freshBin.ok?short(freshBin.stdout):"error:"+freshBin.err;
 for(const suffix of["rlib","rmeta"])copyFileSync(join(newWorld.deps,"lib"+lowName+"-"+lowName+"."+suffix),join(reuse.deps,"lib"+lowName+"-"+lowName+"."+suffix));
 for(const crate of rest)for(const suffix of["rlib","rmeta"])copyFileSync(join(oldWorld.deps,"lib"+crate.name+"-"+crate.name+"."+suffix),join(reuse.deps,"lib"+crate.name+"-"+crate.name+"."+suffix));
 const rebased=rebase(reuse,rest.map(crate=>crate.name));
 if(!rebased.ok){row.reuse="rebase refused: "+rebased.detail;return row;}
 const reused=buildBin(reuse,mainSource,crates.map(c=>c.name),profile.bin);
 row.reuseRun=reused.ok?short(reused.stdout):"error:"+reused.err;
 row.reuseCorrect=freshBin.ok&&reused.ok&&reused.stdout===freshBin.stdout;
 row.reuseVsOldRun=reused.ok&&oldBin.ok?reused.stdout===oldBin.stdout?"same-as-old":"differs-from-old":"n/a";
 return row;
}

const bit=(value:unknown)=>value===true?"1":value===false?"0":"-";
export function compact(row:Row):string{
 const dependents=Object.entries((row.dependents??{}) as Record<string,string>).map(([name,code])=>name.slice(-3)+":"+(code.includes("rlib+")?"R":"r")+(code.includes("norm+")?"N":"n")+(code.includes("meta+")?"M":"m")).join(" ");
 const fresh=row.fresh==="ok"?"":" FRESH:"+String(row.fresh).slice(0,60);
 const reuse=row.reuseCorrect===true?"ok":row.reuseCorrect===false?"WRONG "+String(row.reuseRun??row.reuse).replace(/error:|Undefined symbols for architecture arm64:/gu,"").slice(0,110):String(row.reuse??"");
 return[String(row.variant),"mask"+bit(row.mask_live)+bit(row.mask_staged)+" exp"+bit(row.exportsChanged)+bit(row.parserEqualsNm)+" "+(row.mask_staged===false&&row.exportsChanged===false?"PRED=reuse":"PRED=rekey"),dependents+fresh,"reuse:"+reuse,row.rlibDiff?"DIFF["+String(row.rlibDiff).slice(0,160)+"]":""].join(" | ");
}
