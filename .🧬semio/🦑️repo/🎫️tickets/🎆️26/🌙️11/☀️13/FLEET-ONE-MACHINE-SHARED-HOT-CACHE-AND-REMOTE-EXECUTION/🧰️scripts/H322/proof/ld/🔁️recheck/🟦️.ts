import {existsSync,readFileSync,realpathSync} from "node:fs";
import {basename,dirname,isAbsolute,relative,resolve,sep} from "node:path";
import {resolveModuleV1} from "../../../../../../../../../../../../🧰️framework/🔨️modules/⚙️runtime/🪶️portable/🧭️resolve/🟦️.ts";
import {landHashV1,readLandPolicyV1,type LandChangesetV1,type LandPolicyV1} from "../🟦️.ts";
import {landSuiteLawReasonsV1} from "../⚖️suite-law/🟦️.ts";
import {landCheckedScriptsV1,landDeclaredTestsV1,landResolveSpecifierV1,landSpecifiersV1,landTouchedCratesV1,type LandGateRowV1} from "../🔬️gates/🟦️.ts";

/** 🔁️ What a recheck must run again: the keys of the gates whose inputs changed (`typecheck`, `dangling-imports`, `suite-law`, `tests`, `test:<file>`, `rust`, `bench`), and the verdicts of the first run to keep for the others. */
export type LandRecheckScopeV1=Readonly<{stale:ReadonlySet<string>;previous:readonly LandGateRowV1[]}>;

/** 📸️ The state of the first check a recheck compares with: per gate key the checkout-relative files it depends on, the live digest of each, and the verdicts. */
export type LandSnapshotV1=Readonly<{inputs:Readonly<Record<string,readonly string[]>>;hashes:ReadonlyMap<string,string|null>;rows:readonly LandGateRowV1[]}>;

const EVERY="*";

type TsPathsV1=Readonly<{base:string;paths:Readonly<Record<string,readonly string[]>>}>;

const readJsoncV1=(file:string):Record<string,any>|undefined=>{
 try{return JSON.parse(readFileSync(file,"utf8").replace(/"(?:\\.|[^"\\])*"|\/\/[^\n]*|\/\*[\s\S]*?\*\//gu,part=>part.startsWith('"')?part:"").replace(/,(\s*[}\]])/gu,"$1"));}catch{return undefined;}
};

const tsPathsV1=(file:string,depth:number=0):TsPathsV1|undefined=>{
 const config=depth>8?undefined:readJsoncV1(file);
 if(config===undefined)return undefined;
 const options=config.compilerOptions??{},here=dirname(file);
 if(options.paths!==null&&typeof options.paths==="object")return {base:resolve(here,typeof options.baseUrl==="string"?options.baseUrl:"."),paths:options.paths};
 return typeof config.extends==="string"&&config.extends.startsWith(".")?tsPathsV1(resolve(here,config.extends.endsWith(".json")?config.extends:config.extends+".json"),depth+1):undefined;
};

/** 📦️ The module a bare specifier names, through the resolution the repo itself uses: the `paths` aliases of the nearest `tsconfig.json` (following `extends`) first, then the package resolution of the portable runtime (workspace packages linked into `node_modules`, with their `exports`). Only files inside one of the roots and outside `node_modules` count (a registry package is covered by its locked version, not by its files); `undefined` for anything else, never throws. */
export function landBareResolverV1(roots:readonly string[]):(importer:string,specifier:string)=>string|undefined{
 const real=roots.map(root=>{try{return realpathSync(root);}catch{return resolve(root);}}),aliases=new Map<string,TsPathsV1|null>();
 const inside=(path:string):boolean=>real.some(root=>{const part=relative(root,path);return part!==""&&!part.startsWith("..")&&!isAbsolute(part)&&!part.split(sep).includes("node_modules");});
 const rerooted=(path:string):readonly string[]=>real.flatMap(from=>{const part=relative(from,path);return part===""||part.startsWith("..")||isAbsolute(part)?[]:real.filter(to=>to!==from).map(to=>resolve(to,part));});
 const configured=(directory:string):TsPathsV1|undefined=>{
  if(!real.some(root=>directory===root||directory.startsWith(root+sep)))return undefined;
  if(!aliases.has(directory)){
   const file=resolve(directory,"tsconfig.json");
   aliases.set(directory,(existsSync(file)?tsPathsV1(file):undefined)??null);
  }
  return aliases.get(directory)??configured(dirname(directory));
 };
 return (importer,specifier)=>{
  if(specifier===""||specifier.startsWith(".")||isAbsolute(specifier)||/^[a-z][a-z0-9+.-]*:/iu.test(specifier))return undefined;
  const directory=(()=>{try{return realpathSync(dirname(importer));}catch{return dirname(importer);}})(),config=configured(directory);
  if(config!==undefined){
   let best:{targets:readonly string[];capture:string;length:number}|undefined;
   for(const [pattern,targets] of Object.entries(config.paths)){
    const star=pattern.indexOf("*");
    if(star<0?pattern!==specifier:!(specifier.startsWith(pattern.slice(0,star))&&specifier.endsWith(pattern.slice(star+1))&&specifier.length>=pattern.length-1))continue;
    if(best===undefined||(star<0?pattern.length+1:star)>best.length)best={targets,capture:star<0?"":specifier.slice(star,specifier.length-(pattern.length-star-1)),length:star<0?pattern.length+1:star};
   }
   for(const target of best?.targets??[]){
    const candidate=resolve(config.base,target.replace("*",best!.capture));
    for(const option of [candidate,...rerooted(candidate)]){const found=landResolveSpecifierV1(dirname(option),"./"+basename(option));if(found!==undefined&&inside(found))return found;}
   }
   if(best!==undefined)return undefined;
  }
  for(const from of [directory,...rerooted(directory)])try{const found=resolveModuleV1(specifier,from);if(inside(found))return found;}catch{}
  return undefined;
 };
}

/** 🕸️ The files a set of sources imports, transitively, through relative specifiers and through package names and `tsconfig` aliases that name a file of the checkout (checkout-relative, sorted); sources and imports are read from `root`, and a package file the overlay does not hold from `live`, the checkout the overlay was built from. */
export function landClosureV1(root:string,starts:readonly string[],live:string=root):readonly string[]{
 const roots=[...new Set([root,live])],bare=landBareResolverV1(roots),seen=new Set<string>(),queue=starts.map(file=>resolve(root,file));
 const bases=[...new Set([...roots,...roots.map(base=>{try{return realpathSync(base);}catch{return base;}})])];
 const keyOf=(path:string):string|undefined=>{for(const base of bases){const part=relative(base,path);if(part!==""&&!part.startsWith("..")&&!isAbsolute(part))return part.split(sep).join("/");}return undefined;};
 while(queue.length){
  const path=queue.pop()!,key=keyOf(path);
  if(key===undefined||seen.has(key)||!existsSync(path))continue;
  seen.add(key);
  if(!/\.(?:ts|tsx|mts|cts|mjs|cjs|js)$/u.test(path)||path.endsWith(".d.ts"))continue;
  for(const specifier of landSpecifiersV1(readFileSync(path,"utf8"),true)){
   const found=specifier.startsWith(".")?landResolveSpecifierV1(dirname(path),specifier):bare(path,specifier);
   if(found!==undefined){const part=keyOf(found);queue.push(part!==undefined&&existsSync(resolve(root,part))?resolve(root,part):found);}
  }
 }
 return Object.freeze([...seen].sort());
}

/** 🧮️ The inputs of every gate of a check: the import closure of the checked scripts (type check and dangling imports), of the suite law tests and of each declared test file; a Rust gate depends on everything. */
export function landGateInputsV1(overlay:string,input:Readonly<{scripts:readonly string[];law:readonly string[];tests:readonly string[];rust:boolean}>,live:string=overlay):Readonly<Record<string,readonly string[]>>{
 const inputs:Record<string,readonly string[]>={};
 if(input.scripts.length)inputs.typecheck=landClosureV1(overlay,input.scripts,live);
 if(input.law.length)inputs["suite-law"]=landClosureV1(overlay,input.law,live);
 for(const file of input.tests)inputs["test:"+file]=landClosureV1(overlay,[file],live);
 if(input.rust)inputs.rust=[EVERY];
 return Object.freeze(inputs);
}

/** 🧮️ The inputs of the gates a changeset puts under check in an overlay (the same selection as the gates make). */
export function landChangesetInputsV1(overlay:string,changeset:LandChangesetV1,cacheDirectory:string,limits:LandPolicyV1=readLandPolicyV1(),live:string=overlay):Readonly<Record<string,readonly string[]>>{
 const law=landSuiteLawReasonsV1(changeset.entries,limits.gates.suiteLaw).length>0;
 return landGateInputsV1(overlay,{scripts:landCheckedScriptsV1(overlay,changeset,cacheDirectory,limits),law:law?limits.gates.suiteLaw.tests:[],tests:landDeclaredTestsV1(overlay,changeset).slice(0,limits.gates.maximumTests),rust:landTouchedCratesV1(overlay,changeset,limits).length>0},live);
}

/** 📸️ Records the live digest of every input file a changeset does not itself write, with the verdicts of this run. */
export function landSnapshotV1(root:string,changeset:LandChangesetV1,inputs:Readonly<Record<string,readonly string[]>>,rows:readonly LandGateRowV1[]):LandSnapshotV1{
 const staged=new Set(changeset.entries.map(entry=>entry.path)),hashes=new Map<string,string|null>();
 for(const files of Object.values(inputs))for(const file of files)if(file!==EVERY&&!staged.has(file)&&!hashes.has(file))hashes.set(file,liveDigestV1(root,file));
 return {inputs,hashes,rows};
}

const liveDigestV1=(root:string,file:string):string|null=>{try{return landHashV1(readFileSync(resolve(root,file)));}catch{return null;}};

/** 🔎️ The recorded input files whose live digest is not the recorded one now. */
export const landChangedLiveV1=(root:string,snapshot:LandSnapshotV1):readonly string[]=>Object.freeze([...snapshot.hashes].filter(([file,hash])=>liveDigestV1(root,file)!==hash).map(([file])=>file).sort());

/** 🎯️ The gates a recheck runs again: those with an input among the changed live files (the type check also stands for the dangling-import check, any stale test file for the `tests` gate), the Rust gate and the latency check whenever anything changed. Nothing changed: nothing is stale. */
export function landRecheckScopeV1(snapshot:Pick<LandSnapshotV1,"inputs"|"rows">,changed:readonly string[]):LandRecheckScopeV1{
 const set=new Set(changed),stale=new Set<string>();
 if(set.size){
  stale.add("bench");
  for(const [key,files] of Object.entries(snapshot.inputs))if(files.includes(EVERY)||files.some(file=>set.has(file))){
   stale.add(key);
   if(key==="typecheck")stale.add("dangling-imports");
   if(key.startsWith("test:"))stale.add("tests");
  }
 }
 return {stale,previous:snapshot.rows};
}
