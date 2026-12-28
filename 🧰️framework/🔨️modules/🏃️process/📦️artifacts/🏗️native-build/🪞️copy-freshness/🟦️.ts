import {existsSync,lstatSync,readdirSync,readFileSync,realpathSync,rmSync,statSync,writeFileSync} from "node:fs";
import {basename,dirname,isAbsolute,join,resolve,sep} from "node:path";
import {runtimeParseTomlV1} from "../../../../../📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const L=schema.definitions.Layout.const,T=schema.definitions.Texts.const;

/** 🧾️ One thing a compiled unit was judged by: a file Cargo compares by contents, a path compiled into its output, or a path Cargo compares by modification time. */
export type CopyInputV1=Readonly<{kind:"file"|"embedded"|"mtime";root:"current"|"other"|"none";counterpart?:"same"|"differs"|"missing"}>;
export type CopyUnitV1=Readonly<{id:string;local:boolean;unreadable:boolean;deps:readonly string[];inputs:readonly CopyInputV1[]}>;
export type CopyStaleReasonV1="unreadable"|"input-differs"|"embeds-root"|"mtime-judged"|"depends-on-stale";

/** 🧮️ Which units may not count as fresh in the copy being built, shared with every implementation by `./🧪️tests/🔣️.json`: before a build (`refresh`) also the units judged by time after the root changed and everything that depends on a stale unit; after it (`check`) only what provably read or embeds another copy. Units of third-party packages are always kept. */
export function decideStaleCopyUnitsV1(units:readonly CopyUnitV1[],rootChanged:boolean,mode:"refresh"|"check"):ReadonlyMap<string,CopyStaleReasonV1>{
 const stale=new Map<string,CopyStaleReasonV1>();
 for(const unit of units){
  if(!unit.local)continue;
  const reason:CopyStaleReasonV1|undefined=unit.unreadable?"unreadable":
   unit.inputs.some(input=>input.kind==="file"&&input.root==="other"&&input.counterpart!=="same")?"input-differs":
   unit.inputs.some(input=>input.kind==="embedded"&&input.root==="other")?"embeds-root":
   mode==="refresh"&&rootChanged&&unit.inputs.some(input=>input.kind==="mtime")?"mtime-judged":undefined;
  if(reason!==undefined)stale.set(unit.id,reason);
 }
 if(mode==="refresh"){
  const dependents=new Map<string,string[]>();
  for(const unit of units)if(unit.local)for(const dependency of unit.deps){const list=dependents.get(dependency);if(list)list.push(unit.id);else dependents.set(dependency,[unit.id]);}
  const queue=[...stale.keys()];
  for(let at=0;at<queue.length;at++)for(const id of dependents.get(queue[at]!)??[])if(!stale.has(id)){stale.set(id,"depends-on-stale");queue.push(id);}
 }
 return stale;
}

/** 📜️ The absolute paths and environment values of the dependency record Cargo keeps in a fingerprint directory, `undefined` when the bytes are not that record. Relative paths follow the package or build root of the running build, so Cargo judges them itself.
 * @see https://doc.rust-lang.org/nightly/nightly-rustc/cargo/core/compiler/fingerprint/dep_info/struct.EncodedDepInfo.html */
export function readCargoEncodedDepInfoV1(bytes:Uint8Array):Readonly<{paths:readonly string[];values:readonly string[]}>|undefined{
 const data=Buffer.from(bytes.buffer,bytes.byteOffset,bytes.byteLength),paths:string[]=[],values:string[]=[];let at=0;
 const byte=()=>data.readUInt8(at++),word=()=>{const value=data.readUInt32LE(at);at+=4;return value;},text=()=>{const length=word();if(at+length>data.length)throw RangeError("short");const value=data.toString("utf8",at,at+length);at+=length;return value;};
 try{
  if(word()!==1||byte()!==255||byte()!==1)return undefined;
  for(let count=word();count>0;count--){byte();const path=text();if(isAbsolute(path))paths.push(path);if(byte()){at+=8;text();}}
  for(let count=word();count>0;count--){text();if(byte())values.push(text());}
  return at===data.length?{paths,values}:undefined;
 }catch{return undefined;}
}

const under=(path:string,root:string)=>path===root||path.startsWith(root+sep);
const physical=(path:string):string=>{try{return realpathSync(path);}catch{const parent=dirname(path);return parent===path?path:join(physical(parent),basename(path));}};

/** 🌳️ The same bytes at both paths, for a directory the same names with the same bytes. */
function sameContentsV1(left:string,right:string):boolean{
 try{
  const a=statSync(left),b=statSync(right);
  if(a.isDirectory()!==b.isDirectory())return false;
  if(!a.isDirectory())return a.size===b.size&&readFileSync(left).equals(readFileSync(right));
  const names=readdirSync(left).sort();
  return names.join("\0")===readdirSync(right).sort().join("\0")&&names.every(name=>sameContentsV1(join(left,name),join(right,name)));
 }catch{return false;}
}

/** 🧭️ Places a recorded absolute path against the copy being built: in it, in another workspace (the outermost directory above it that has a `Cargo.lock`, a `[workspace]` manifest and whose path below it exists in this copy too) with or without the same contents at the same place, gone (a value compiled into a unit only when it lay beside this copy), or no workspace path at all. */
function copyPlacerV1(root:string,outputs:readonly string[]):(path:string,kind:CopyInputV1["kind"])=>Omit<CopyInputV1,"kind">{
 const workspaces=new Map<string,boolean>(),placed=new Map<string,Omit<CopyInputV1,"kind">>();
 const workspace=(directory:string):boolean=>{let known=workspaces.get(directory);if(known===undefined){try{known=existsSync(join(directory,"Cargo.lock"))&&/^\s*\[workspace\]/mu.test(readFileSync(join(directory,"Cargo.toml"),"utf8"));}catch{known=false;}workspaces.set(directory,known);}return known;};
 return (recorded,kind)=>{
  const key=kind+"\0"+recorded;let row=placed.get(key);if(row)return row;
  const path=physical(resolve(recorded));
  if(under(path,root))row={root:"current"};
  else if(outputs.some(output=>under(path,output)))row={root:"none"};
  else{
   const others:string[]=[];for(let directory=dirname(path);dirname(directory)!==directory;directory=dirname(directory))if(workspace(directory))others.unshift(directory);
   const other=others.find(directory=>existsSync(join(root,path.slice(directory.length+1))))??others[0];
   if(other===undefined)row=!existsSync(path)&&(kind!=="embedded"||under(path,dirname(root)))?{root:"other",counterpart:"missing"}:{root:"none"};
   else{const counterpart=join(root,path.slice(other.length+1));row=kind==="embedded"?{root:"other"}:{root:"other",counterpart:!existsSync(counterpart)?"missing":sameContentsV1(path,counterpart)?"same":"differs"};}
  }
  placed.set(key,row);return row;
 };
}

/** 🏠️ The packages of the workspace at `root` itself: the entries of its lock file that name no source. */
export function localCargoPackagesV1(root:string):ReadonlySet<string>{
 const lock=runtimeParseTomlV1(readFileSync(join(root,"Cargo.lock"),"utf8")) as {package?:{name:string;source?:string}[]};
 return new Set((lock.package??[]).filter(row=>row.source===undefined).map(row=>row.name));
}

function unitDirectoriesV1(build:string):{name:string;directory:string}[]{
 const found:{name:string;directory:string}[]=[],list=(path:string):string[]=>{try{return readdirSync(path,{withFileTypes:true}).filter(entry=>entry.isDirectory()).map(entry=>entry.name);}catch{return [];}};
 const search=(path:string,depth:number):void=>{for(const name of list(path)){const child=join(path,name);
  if(name===L.buildDirectory){for(const pack of list(child))for(const hash of list(join(child,pack))){const directory=join(child,pack,hash);if(existsSync(join(directory,L.fingerprintDirectory)))found.push({name:pack,directory});}}
  else if(depth<L.maximumSearchDepth)search(child,depth+1);}};
 search(build,1);return found;
}

type ObservedUnitV1=CopyUnitV1&Readonly<{directory:string;name:string}>;

/** 🔎️ Reads what every local unit of a build directory was judged by, placed against `root`. */
function observeCopyUnitsV1(build:string,root:string,outputs:readonly string[],check:()=>void,report:(line:string)=>void):ObservedUnitV1[]{
 const local=localCargoPackagesV1(root),place=copyPlacerV1(root,[physical(build),...outputs.map(physical)]),producers=new Map<string,string>(),rows:(ObservedUnitV1&{needs:string[]})[]=[];
 const found=unitDirectoriesV1(build).filter(unit=>local.has(unit.name));let shown=0;
 const progress=(done:number)=>{shown=Date.now();for(const language of ["en","de"] as const)report(T[language].scanning.replace("{root}",root).replace("{done}",String(done)).replace("{total}",String(found.length)));};
 progress(0);
 for(const [done,{name,directory}] of found.entries()){
  check();
  if(Date.now()-shown>=L.progressMilliseconds)progress(done);
  const fingerprint=join(directory,L.fingerprintDirectory),inputs:CopyInputV1[]=[],needs:string[]=[];let unreadable=false;
  const add=(kind:CopyInputV1["kind"],path:string)=>{inputs.push({kind,...place(path,kind)});};
  try{
   for(const file of readdirSync(fingerprint)){
    const path=join(fingerprint,file);
    if(file.startsWith("dep-")){const record=readCargoEncodedDepInfoV1(readFileSync(path));if(!record){unreadable=true;continue;}for(const read of record.paths)add("file",read);for(const value of record.values)if(isAbsolute(value))add("embedded",value);}
    else if(file.endsWith(".json")){
     const text=readFileSync(path,"utf8"),value=JSON.parse(text) as {local?:Record<string,{paths?:string[]}>[]};
     for(const match of text.matchAll(/\[\d+,"[^"]*",(?:true|false),(\d+)\]/gu))needs.push(match[1]!);
     for(const entry of value.local??[]){
      if("Precalculated" in entry)inputs.push({kind:"mtime",root:"none"});
      for(const read of entry.RerunIfChanged?.paths??[]){if(isAbsolute(read))add("file",read);else inputs.push({kind:"mtime",root:"none"});}
     }
    }else if(file!=="invoked.timestamp"){const hex=readFileSync(path,"utf8").trim();if(/^[0-9a-f]{16}$/u.test(hex))producers.set(Buffer.from(hex,"hex").readBigUInt64LE().toString(),directory);}
   }
   const out=join(directory,L.outputDirectory);
   if(existsSync(out))for(const file of readdirSync(out))if(file.endsWith(".d"))for(const match of readFileSync(join(out,file),"utf8").matchAll(/^# env-dep:[^=\n]+=(.+)$/gmu))if(isAbsolute(match[1]!))add("embedded",match[1]!);
   const run=join(directory,...L.runOutput);
   if(existsSync(run))for(const match of readFileSync(run,"utf8").matchAll(/^cargo::?rustc-env=[^=\n]+=(.+)$/gmu))if(isAbsolute(match[1]!))add("embedded",match[1]!);
  }catch{unreadable=true;}
  rows.push({id:directory,name,directory,local:true,unreadable,deps:[],needs,inputs});
 }
 progress(found.length);
 return rows.map(({needs,...row})=>({...row,deps:needs.flatMap(need=>producers.get(need)??[])}));
}

/** 🚫️ The named bilingual refusal of a build whose units read another source copy. */
export class CopyStaleErrorV1 extends Error{
 readonly code="source-copy-stale" as const;readonly en:string;readonly de:string;readonly root:string;readonly units:readonly Readonly<{unit:string;reason:CopyStaleReasonV1}>[];
 constructor(root:string,units:readonly Readonly<{unit:string;reason:CopyStaleReasonV1}>[]){
  const text=(language:"en"|"de")=>T[language].stale.replace("{count}",String(units.length)).replace("{root}",root).replace("{unit}",units[0]!.unit).replace("{reason}",units[0]!.reason),en=text("en"),de=text("de");
  super(en+" | "+de);this.name="CopyStaleErrorV1";this.en=en;this.de=de;this.root=root;this.units=units;
 }
}

export type CopyBuildV1=Readonly<{buildDirectory:string;sourceRoot:string;outputDirectories?:readonly string[];check?:()=>void}>;
const writeLineV1=(line:string)=>{process.stderr.write(line+"\n");};
const unitNameV1=(unit:ObservedUnitV1)=>unit.name+" "+basename(unit.directory);

/** 🔄️ Before a build of `sourceRoot` in a build directory another copy may have filled: removes the fingerprint of every local unit that may not count as fresh, so that Cargo compiles it again; third-party units stay. Returns what it removed. */
export function refreshCopyBuildDirectoryV1(build:CopyBuildV1,report:(line:string)=>void=writeLineV1):readonly Readonly<{unit:string;reason:CopyStaleReasonV1}>[]{
 if(!existsSync(build.buildDirectory)||!existsSync(join(build.sourceRoot,"Cargo.lock")))return [];
 const root=physical(resolve(build.sourceRoot)),check=build.check??(()=>{}),marker=join(build.buildDirectory,L.marker);
 let previous:string|undefined;try{previous=readFileSync(marker,"utf8");}catch{}
 const units=observeCopyUnitsV1(build.buildDirectory,root,build.outputDirectories??[],check,report),stale=decideStaleCopyUnitsV1(units,previous!==root,"refresh"),removed:{unit:string;reason:CopyStaleReasonV1}[]=[];
 for(const unit of units){const reason=stale.get(unit.id);if(reason===undefined)continue;check();rmSync(join(unit.directory,L.fingerprintDirectory),{recursive:true,force:true});removed.push({unit:unitNameV1(unit),reason});}
 writeFileSync(marker,root);
 if(removed.length)for(const language of ["en","de"] as const)report(T[language].refreshed.replace("{count}",String(removed.length)).replace("{root}",root));
 return removed;
}

/** 🛑️ After a build and before anything of it is published: refuses with `CopyStaleErrorV1` while any local unit read or embeds another copy. */
export function requireCopyBuildFreshV1(build:CopyBuildV1,report:(line:string)=>void=writeLineV1):void{
 if(!existsSync(join(build.sourceRoot,"Cargo.lock")))return;
 const root=physical(resolve(build.sourceRoot)),units=observeCopyUnitsV1(build.buildDirectory,root,build.outputDirectories??[],build.check??(()=>{}),report),stale=decideStaleCopyUnitsV1(units,false,"check");
 const found=units.flatMap(unit=>{const reason=stale.get(unit.id);return reason===undefined?[]:[{unit:unitNameV1(unit),reason}];});
 if(found.length)throw new CopyStaleErrorV1(root,found);
}
