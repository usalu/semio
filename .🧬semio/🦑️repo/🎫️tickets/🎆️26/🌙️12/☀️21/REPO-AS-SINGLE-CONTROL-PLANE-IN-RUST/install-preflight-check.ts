import {spawnSync} from "node:child_process";
import {existsSync,readdirSync,readFileSync,statSync} from "node:fs";
import {basename,dirname,join,resolve} from "node:path";
import policy from "./install-preflight-policy.json" with {type:"json"};
import {relativeSpecifiersOfSourceV1,unresolvedImportsOfSourceV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧱️module-cut/🟦️.ts";
import {sealedPolicyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🟦️.ts";
import {limitsExcessV1,limitsMeasureCrateV1,limitsReadCrateV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts";
import {catalogueRuntimeFromTextV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/🗜️runtime/🟦️.ts";
import {censusNxAuthorizerSourcesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts";
import {createNxAuthorizerReadSessionV1,withNxAuthorizerReadSessionV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🔒️read-session/🟦️.ts";
import {manifestClosureV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🧮️manifest-closure/🟦️.ts";
import {cargoMissingMembersV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🎯️need/🟦️.ts";
import {cargoSourceBoundaryPressureV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts";
import {rustEmbeddedCeilingV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

/** 🪞️ Generated copy of the module of `ports/install-preflight/install-preflight.patch`, so that `install-repo.sh check` asks the same questions before the patch applies; delete it once it has. */


/** 🧾️ One answer of the install preflight: a refusal the install would raise later, or with `refuses` false a warning. */
export type InstallPreflightRowV1=Readonly<{kind:"import"|"boundary"|"near"|"crate"|"member"|"lock"|"offline"|"cargo"|"catalogue"|"entry"|"closure";path:string;line?:number;detail?:string;refuses:boolean}>;
export type InstallPreflightReportV1=Readonly<{rows:readonly InstallPreflightRowV1[];entries:number;files:number;crates:number;milliseconds:number}>;
/** 🔌️ The seams of the preflight: `lock` answers why Cargo refuses the locked, offline reading, undefined when it holds. */
export type InstallPreflightPortsV1=Readonly<{roots?:readonly string[];lock?:(root:string,manifest:string)=>InstallCargoRefusalV1|undefined;signal?:AbortSignal;say?:(line:string)=>void}>;

const MODULE=/\.[cm]?[jt]sx?$/u,CATALOGUE="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations";

/** 🔒️ Why Cargo refuses the locked, offline reading of a workspace: the lock does not fit the manifests, a package is not on this machine, or Cargo could not run at all. */
export type InstallCargoRefusalV1=Readonly<{kind:"lock"|"offline"|"cargo";detail:string}>;

/** 🩻️ Tells the two ordinary refusals of Cargo apart by its own words: a lock that would have to change, and a package that is not here while nothing may be downloaded.
 * @see https://doc.rust-lang.org/cargo/commands/cargo-metadata.html */
export function installCargoRefusalV1(said:string):InstallCargoRefusalV1{
 const lines=said.split("\n").map(line=>line.trim()),detail=lines.find(line=>line.startsWith("error"))??lines.find(Boolean)??"cargo metadata";
 return{kind:new RegExp(policy.cargoRefusals.lock,"u").test(said)?"lock":new RegExp(policy.cargoRefusals.offline,"u").test(said)?"offline":"cargo",detail};
}

/** 📦️ Asks Cargo, without letting it write or download anything, whether the lock of the workspace of `manifest` holds. */
export function installLockRefusalV1(root:string,manifest:string,environment:Readonly<Record<string,string|undefined>>=process.env):InstallCargoRefusalV1|undefined{
 const run=spawnSync("cargo",["metadata","--locked","--offline","--format-version","1","--manifest-path",join(root,manifest)],{cwd:root,encoding:"utf8",stdio:["ignore","ignore","pipe"],timeout:policy.lockTimeoutMilliseconds,env:{...environment,CARGO_NET_OFFLINE:"true",RUSTUP_AUTO_INSTALL:"0",RUSTC:environment.RUSTC||"rustc",RUSTC_WRAPPER:""}});
 return run.status===0?undefined:installCargoRefusalV1(run.error?.message??run.stderr);
}

/** 🔭️ Asks, before an install copies or compiles anything, what its sealed promotion and its frozen release preflight would refuse, with the functions those use: the files each sealed entry seals, walked by the installer's own source traversal, and their unresolved relative imports, the source and embedded boundaries of every crate in the closure of the installed binaries, absent workspace members, a stale lock and a stale compiled operation catalogue.
 * @see ./🧬️schema/🔣️.json
 * @see ./🧪️tests/🟦️.test.ts */
export async function installPreflightV1(workspace:string,ports:InstallPreflightPortsV1={}):Promise<InstallPreflightReportV1>{
 const root=resolve(workspace),started=performance.now(),rows:InstallPreflightRowV1[]=[],add=(row:InstallPreflightRowV1)=>{if(rows.length<policy.maximumRows)rows.push(row);};
 const exact=(path:string):boolean=>{const full=join(root,path);return existsSync(full)&&(resolve(full)===root||readdirSync(dirname(full)).includes(basename(full)));};
 const sealed=join(root,sealedPolicyV1.cacheDirectory),entries:string[]=[];
 for(const key of existsSync(sealed)?readdirSync(sealed):[])try{const {entry}=JSON.parse(readFileSync(join(sealed,key,"current.json"),"utf8")) as {entry?:unknown};if(typeof entry==="string")entries.push(entry);}catch{}
 const seen=new Set<string>(),queue:string[]=[],sources=new Set<string>(),session=createNxAuthorizerReadSessionV1(),signal=ports.signal??new AbortController().signal;
 let walked=0;
 for(const entry of entries){
  signal.throwIfAborted();
  if(!exact(entry)){add({kind:"entry",path:entry,refuses:false});continue;}
  queue.push(entry);
  ports.say?.(`${++walked}/${entries.length} ${entry}`);
  try{for(const source of(await withNxAuthorizerReadSessionV1(session,()=>censusNxAuthorizerSourcesV1(root,entry,signal,{installed:true}))).sources){sources.add(source.path);queue.push(source.path);}}
  catch(error){signal.throwIfAborted();add({kind:"closure",path:entry,detail:(error instanceof Error?error.message:String(error)).split("\n")[0]!,refuses:true});}
 }
 while(queue.length){
  ports.signal?.throwIfAborted();
  const file=queue.pop()!;
  if(seen.has(file)||!MODULE.test(file))continue;
  seen.add(file);
  const text=readFileSync(join(root,file),"utf8");
  for(const spec of unresolvedImportsOfSourceV1(file,text,exact))add({kind:"import",path:file,line:text.slice(0,Math.max(0,text.indexOf(spec))).split("\n").length,detail:spec,refuses:true});
  for(const spec of relativeSpecifiersOfSourceV1(text)){const target=join(dirname(file),spec).split("\\").join("/");if(exact(target)&&statSync(join(root,target)).isFile())queue.push(target);}
 }
 for(const gap of cargoMissingMembersV1(root,ports.signal))add({kind:"member",path:gap.directory,refuses:true});
 if(existsSync(join(root,CATALOGUE,"🔣️catalog.json"))){
  const read=(name:string)=>{try{return readFileSync(join(root,CATALOGUE,name),"utf8");}catch{return "";}};
  if(read("🗜️runtime/🔣️.json")!==catalogueRuntimeFromTextV1(read("🔣️catalog.json")))add({kind:"catalogue",path:CATALOGUE+"/🔣️catalog.json",refuses:true});
 }
 const roots=ports.roots??policy.roots,{crates}=manifestClosureV1(root,roots,{scope:"package"});
 let done=0;
 for(const member of crates){
  ports.signal?.throwIfAborted();
  if(++done%100===0)ports.say?.(`${done}/${crates.length}`);
  const crate=limitsReadCrateV1(root,join(member.directory,"Cargo.toml").split("\\").join("/"));
  const closure=crate&&await limitsMeasureCrateV1(root,{...crate,entries:crate.entries.filter(entry=>entry.kind==="lib"||entry.kind==="bin"||entry.kind==="build")},{deferCompilerGenerated:false,...ports.signal?{signal:ports.signal}:{}});
  if(!crate||!closure){add({kind:"crate",path:member.name,detail:member.directory,refuses:true});continue;}
  const observed={files:closure.physical.files.value,bytes:closure.physical.bytes.value,lines:closure.lines},limits={files:crate.boundary.maxSourceFiles,bytes:crate.boundary.maxSourceBytes,lines:crate.boundary.maxActiveLines};
  const over=limitsExcessV1(crate,closure).map(axis=>`${axis} ${observed[axis]}/${limits[axis]}`);
  if(closure.embedded.files>rustEmbeddedCeilingV1.files||closure.embedded.bytes>rustEmbeddedCeilingV1.bytes)over.push(`embedded files ${closure.embedded.files}/${rustEmbeddedCeilingV1.files}, bytes ${closure.embedded.bytes}/${rustEmbeddedCeilingV1.bytes}`);
  if(over.length)add({kind:"boundary",path:member.name,detail:over.join(", "),refuses:true});
  else{
   const near=cargoSourceBoundaryPressureV1(crate.boundary,observed,policy.nearRatio).map(row=>`${row.count} ${row.observed}/${row.limit}`);
   if(near.length)add({kind:"near",path:member.name,detail:near.join(", "),refuses:false});
  }
 }
 const refusal=(ports.lock??installLockRefusalV1)(root,join(roots[0]!,"Cargo.toml"));
 if(refusal!==undefined)add({...refusal,path:"Cargo.lock",refuses:true});
 return{rows,entries:entries.length,files:new Set([...sources,...seen]).size,crates:crates.length,milliseconds:performance.now()-started};
}

/** 🗣️ The report as lines, English and German one after the other: warnings, then refusals, then the summary. */
export function installPreflightLinesV1(report:InstallPreflightReportV1):readonly string[]{
 const fill=(language:"en"|"de",key:keyof typeof policy.texts.en,values:Readonly<Record<string,unknown>>)=>policy.texts[language][key].replace(/\{(\w+)\}/gu,(_,name:string)=>String(values[name]??""));
 const both=(key:keyof typeof policy.texts.en,values:Readonly<Record<string,unknown>>)=>`${fill("en",key,values)} / ${fill("de",key,values)}`;
 const ordered=[...report.rows].sort((a,b)=>Number(a.refuses)-Number(b.refuses));
 return[...ordered.map(row=>both(row.kind,{...row,percent:policy.nearRatio*100})),both("summary",{...report,breaches:report.rows.filter(row=>row.refuses).length,seconds:(report.milliseconds/1000).toFixed(1)})];
}

/** 🚦️ Runs the preflight and refuses the install with every finding when one of them would refuse it later. */
export async function requireInstallPreflightV1(workspace:string,ports:InstallPreflightPortsV1={}):Promise<void>{
 const report=await installPreflightV1(workspace,ports),lines=installPreflightLinesV1(report);
 for(const line of lines)ports.say?.(line);
 if(report.rows.some(row=>row.refuses))throw Error(`${policy.texts.en.refused} / ${policy.texts.de.refused}\n${lines.join("\n")}`);
}

if(import.meta.main){
 const report=await installPreflightV1(process.argv[2]??process.cwd());
 for(const line of installPreflightLinesV1(report))console.log(line);
 process.exit(report.rows.some(row=>row.refuses)?1:0);
}
