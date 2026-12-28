import {statSync} from "node:fs";
import {posix,join} from "node:path";
import policy from "../🔣️.json" with {type:"json"};
import {limitsBaseReadV1,type LimitsBaseV1} from "../⚖️judge/🟦️.ts";
import {limitsCratesOfV1,type LimitsCratePortsV1,type LimitsCrateV1} from "../🦀️crates/🟦️.ts";
import {moduleCandidatesV1,moduleMountsV1,type ModuleMountV1,type ModulePathFindingV1} from "../🧭️module-paths/🟦️.ts";
import {rustTokensV1,type RustTokenV1} from "../🧾️rust-source/🟦️.ts";
import {rustReadManifestV1,type RustManifestV1} from "../../🦀️rust-change/🧭️ownership/🟦️.ts";

/** 🔗️ A name a build cannot resolve or resolves twice: a crate used and not declared, an item declared twice in one module scope, a called function no source declares. */
export type ReferenceFindingV1=Readonly<{code:"crate-undeclared"|"name-duplicate"|"function-undefined"|"function-removed";file:string;item:string;line:number;detail:Readonly<Record<string,string>>}>;
/** 🧾️ What one Rust source says about names. `bound` holds every name it declares, binds or imports; `opaque` marks a source that splices generated code in. */
export type ReferenceFactsV1=Readonly<{aliases:ReadonlySet<string>;tested:readonly (readonly [number,number])[];crates:ReadonlyMap<string,number>;duplicates:readonly Readonly<{name:string;line:number}>[];bound:ReadonlySet<string>;calls:ReadonlyMap<string,number>;qualified:readonly Readonly<{crate:string;name:string;line:number}>[];globs:ReadonlySet<string>;opaque:boolean}>;
/** 📦️ What the findings of the named files are made of, and whether some dependants were left unread. */
export type ReferenceReportV1=Readonly<{sources:readonly string[];modulePaths:readonly ModulePathFindingV1[];findings:readonly ReferenceFindingV1[];dependants:number;unread:number}>;

const OPEN="([{",CLOSE=")]}";
const SNAKE=/^[a-z][a-z0-9]*_[a-z0-9_]+$/u;
const BINDERS=new Set(["fn","let","mut","for","ref","struct","enum","trait","type","const","static","mod","union","as"]);
const AFTER=new Set([":",",","|",")","@","="]);
const ITEMS=new Set(["fn","struct","enum","trait","type","const","static"]);
const GENERIC=new Set(["<",",","*"]);
const VALUES=new Set(["fn","const","static"]);
const PRELUDE=new Set(["size_of","size_of_val","align_of","align_of_val"]);
const ITEM=new Set(["mod","fn","impl","struct","enum","use","trait","static","const","type","extern","macro_rules","unsafe","async","union"]);
const QUOTING=new Set(["quote","quote_spanned","parse_quote","stringify"]);

const paths=(tokens:readonly RustTokenV1[]):readonly RustTokenV1[]=>{
 const out:RustTokenV1[]=[];
 for(let at=0;at<tokens.length;at++){
  const one=tokens[at]!,next=tokens[at+1];
  if(one.kind==="p"&&one.text===":"&&next?.kind==="p"&&next.text===":"){out.push({...one,text:"::"});at++;}
  else out.push(one);
 }
 return out;
};

/** 🔬️ Reads the names of one source from its tokens, so that comments and strings never count. `prefix` selects the workspace crates. */
export function referenceFactsV1(source:string,prefix:string=policy.references.prefix,production=false,rawTokens:readonly RustTokenV1[]=rustTokensV1(source)):ReferenceFactsV1{
 const tokens=paths(rawTokens),text=(at:number):string=>tokens[at]?.kind==="str"||tokens[at]?.kind==="chr"?"":tokens[at]?.text??"",id=(at:number):boolean=>tokens[at]?.kind==="id";
 const partner=new Int32Array(tokens.length).fill(-1),open:number[]=[];
 for(let at=0;at<tokens.length;at++){
  if(tokens[at]!.kind!=="p")continue;
  if(OPEN.includes(tokens[at]!.text))open.push(at);
  else if(CLOSE.includes(tokens[at]!.text)){const from=open.pop();if(from!==undefined){partner[from]=at;partner[at]=from;}}
 }
 const end=(at:number):number=>partner[at]!>at?partner[at]!:tokens.length-1;
 const skipped=new Uint8Array(tokens.length);
 for(let at=0;at<tokens.length;at++){
  let from=-1;
  if(text(at)==="macro_rules"&&text(at+1)==="!")from=at+3;
  else if(QUOTING.has(text(at))&&text(at+1)==="!")from=at+2;
  else if(text(at)==="#"&&(text(at+1)==="["||text(at+1)==="!"&&text(at+2)==="["))from=text(at+1)==="["?at+1:at+2;
  if(from>=0&&OPEN.includes(text(from))&&text(from)!=="")skipped.fill(1,from,end(from)+1);
 }
 const tested:[number,number][]=[];
 if(production)for(let at=0;at<tokens.length;at++){
  if(text(at)!=="#"||text(at+1)!=="[")continue;
  let gated=false,next=at;
  while(text(next)==="#"&&text(next+1)==="["){
   const close=end(next+1),words=tokens.slice(next+2,close).map(one=>one.text);
   if(words[0]==="test"||words[0]==="cfg"&&words.includes("test")&&!words.includes("not")&&!words.includes("any"))gated=true;
   next=close+1;
  }
  if(!gated||!ITEM.has(text(text(next)==="pub"?text(next+1)==="("?end(next+1)+1:next+1:next))){at=next-1;continue;}
  let stop=next;
  while(stop<tokens.length&&text(stop)!==";"&&text(stop)!=="{")stop=OPEN.includes(text(stop))&&text(stop)!==""?end(stop)+1:stop+1;
  if(text(stop)==="{")stop=end(stop);
  stop=Math.min(stop,tokens.length-1);
  skipped.fill(1,at,stop+1);tested.push([tokens[at]!.line,tokens[stop]!.line]);at=stop;
 }
 const aliases=new Set<string>();
 const crates=new Map<string,number>(),bound=new Set<string>(),calls=new Map<string,number>(),qualified:{crate:string;name:string;line:number}[]=[],globs=new Set<string>(),duplicates:{name:string;line:number}[]=[];
 let opaque=false;
 for(let at=0;at<tokens.length;at++){
  if(!id(at)){if(text(at)==="$"&&id(at+1))bound.add(text(at+1));continue;}
  const word=text(at),line=tokens[at]!.line,before=text(at-1);
  if(word==="include"&&text(at+1)==="!")opaque=true;
  if(word==="extern"&&text(at+1)==="crate"&&text(at+3)==="as"&&id(at+4))aliases.add(text(at+4));
  if(BINDERS.has(word)){let next=at+1;while(text(next)==="mut"||text(next)==="ref")next++;if(id(next))bound.add(text(next).replace(/^r#/u,""));}
  if(AFTER.has(text(at+1)))bound.add(word);
  if(word==="use"){
   let stop=at+1;while(stop<tokens.length&&text(stop)!==";")stop++;
   for(let one=at+1;one<stop;one++){
    if(!id(one))continue;
    bound.add(text(one));
    if(skipped[at]!==1&&text(one).startsWith(prefix)&&(one===at+1||one===at+2&&text(at+1)==="::"))crates.set(text(one),crates.get(text(one))??tokens[one]!.line);
   }
   const exported=before==="pub"||before===")";
   for(let one=at+1;one<stop;one++)if(text(one)==="*"||exported&&text(one).startsWith(prefix)){const head=text(at+1)==="::"?text(at+2):text(at+1)==="{"?text(one):text(at+1);if(head.startsWith(prefix))globs.add(head);}
  }
  if(skipped[at]===1||before==="$")continue;
  if(word.startsWith(prefix)&&text(at+1)==="::"&&(before!=="::"||!id(at-2)&&text(at-2)!==">")){
   if(!crates.has(word))crates.set(word,line);
   let last=at;while(text(last+1)==="::"&&id(last+2))last+=2;
   if(last>at&&text(last+1)==="("&&SNAKE.test(text(last)))qualified.push({crate:word,name:text(last),line:tokens[last]!.line});
  }
  if(text(at+1)==="("&&SNAKE.test(word)&&before!=="."&&before!=="::"&&before!=="fn"&&!calls.has(word))calls.set(word,line);
 }
 const scope=(from:number,to:number):void=>{
  const seen=new Set<string>();
  let gated=false;
  for(let at=from;at<to;at++){
   const word=text(at);
   if(word==="#"&&text(at+1)==="["){const close=end(at+1);for(let one=at+2;one<close;one++)if(text(one)==="cfg"||text(one)==="cfg_attr")gated=true;at=close;continue;}
   if(word==="mod"&&id(at+1)&&text(at+2)==="{"){scope(at+3,end(at+2));at=end(at+2);gated=false;continue;}
   if(ITEMS.has(word)&&id(at+1)&&!GENERIC.has(text(at-1))&&!(word==="const"&&text(at+1)==="fn")){
    const name=text(at+1),key=(VALUES.has(word)?"value ":"type ")+name;
    if(!gated&&name!=="_"){if(seen.has(key))duplicates.push({name,line:tokens[at+1]!.line});seen.add(key);}
   }
   if(OPEN.includes(word)&&word!==""){at=end(at);if(word==="{")gated=false;continue;}
   if(word===";")gated=false;
  }
 };
 scope(0,tokens.length);
 return {aliases,tested,crates,duplicates,bound,calls,qualified,globs,opaque};
}

/** 🧭️ Reads name facts and module mounts from the same Rust token stream. */
export function referenceSourceV1(source:string,production=false):Readonly<{facts:ReferenceFactsV1;mounts:readonly ModuleMountV1[]}>{
 const tokens=rustTokensV1(source);
 return {facts:referenceFactsV1(source,policy.references.prefix,production,tokens),mounts:moduleMountsV1(source,tokens)};
}

type Source=Readonly<{facts:ReferenceFactsV1;mounted:readonly string[]}>;
const PLAIN=/^[ \t]*(?:pub(?:\([^)\n]*\))?[ \t]+)?mod[ \t]+(\w+)[ \t]*;/gmu;

function reader(root:string,content:(path:string)=>Uint8Array|null,isFile:(path:string)=>boolean,production:boolean,missing:Map<string,readonly ModulePathFindingV1[]>):(file:string)=>Source|undefined{
 const memo=new Map<string,{value:Source|undefined;bytes:number}>();
 let retained=0;
 return file=>{
  const cached=memo.get(file);
  if(cached!==undefined){memo.delete(file);memo.set(file,cached);return cached.value;}
  const bytes=content(file);
  let found:Source|undefined;
  if(bytes!==null){
   const source=Buffer.from(bytes).toString("utf8"),mounted=new Set<string>(),named=new Set<string>();
   const {facts,mounts}=referenceSourceV1(source,production),built=(line:number):boolean=>!facts.tested.some(([from,to])=>line>=from&&line<=to);
   const absent:ModulePathFindingV1[]=[],checkPaths=/#\s*\[\s*path\b/u.test(source);
   for(const mount of mounts.filter(one=>built(one.line))){
    named.add(mount.module);const candidates=moduleCandidatesV1(file,mount),one=candidates?.find(isFile);
    if(one!==undefined)mounted.add(one);
    else if(checkPaths&&candidates!==undefined)absent.push({code:"path-missing",file,item:mount.path,line:mount.line,detail:{module:mount.module,target:candidates.join(" | ")}});
   }
   if(absent.length)missing.set(file,absent);else missing.delete(file);
   const directory=posix.dirname(file),stem=posix.basename(file,".rs"),bases=[directory,posix.join(directory,stem)];
   for(const match of source.matchAll(PLAIN)){
    const name=match[1]!;
    if(named.has(name)||!built(source.slice(0,match.index).split("\n").length))continue;
    const one=bases.flatMap(base=>[posix.join(base,name+".rs"),posix.join(base,name,"mod.rs")]).find(isFile);
    if(one!==undefined)mounted.add(one);
   }
   found={facts,mounted:[...mounted]};
  }
  const weight=bytes?.byteLength??0;
  if(weight<=8*1024*1024){
   memo.set(file,{value:found,bytes:weight});retained+=weight;
   while(memo.size>512||retained>8*1024*1024){const key=memo.keys().next().value!;retained-=memo.get(key)!.bytes;memo.delete(key);}
  }
  return found;
 };
}

/** 🔗️ The findings of the crates that mount one of the changed or removed Rust files or own a changed manifest, and of the calls their direct dependants make into them. Nothing is compiled and only the manifests of the declared workspaces and the sources of those crates are read. */
export function referenceCheckV1(root:string,paths:readonly string[],ports:LimitsCratePortsV1={},limits:typeof policy=policy,base:LimitsBaseV1=new Map(),production=false):ReferenceReportV1{
 const missing=new Map<string,readonly ModulePathFindingV1[]>(),content=limitsBaseReadV1(root,base),isFile=(path:string):boolean=>base.has(path)?base.get(path)!==null:statSync(join(root,path),{throwIfNoEntry:false})?.isFile()===true,read=reader(root,content,isFile,production,missing),packages=new Map<string,string>(),manifests=new Map<string,RustManifestV1|undefined>();
 const manifestAt=(path:string):RustManifestV1|undefined=>{
  if(!manifests.has(path)){const bytes=content(path);manifests.set(path,bytes===null?undefined:rustReadManifestV1(Buffer.from(bytes).toString("utf8")));}
  return manifests.get(path);
 };
 const spaces=new Map<string,string>();
 const workspace=(path:string):void=>{
  if(spaces.has(path))return;
  const bytes=content(path);
  if(bytes===null)return;
  const text=Buffer.from(bytes).toString("utf8");
  spaces.set(path,text);
  const lock=content(posix.join(posix.dirname(path),limits.lock.lock));
  if(lock!==null)for(const match of Buffer.from(lock).toString("utf8").matchAll(/^name = "([^"]+)"/gmu))packages.set(match[1]!.replace(/-/gu,"_"),match[1]!);
 };
 for(const path of limits.references.workspaces)workspace(path);
 const closures=new Map<string,ReadonlySet<string>>();
 const closure=(crate:LimitsCrateV1):ReadonlySet<string>=>{
  let found=closures.get(crate.manifest);
  if(found!==undefined)return found;
  const files=new Set<string>(),todo=crate.entries.filter(entry=>!production||entry.kind==="lib"||entry.kind==="build").map(entry=>posix.relative(root,entry.path));
  while(todo.length){const file=todo.pop()!;if(files.has(file))continue;const source=read(file);if(source===undefined)continue;files.add(file);todo.push(...source.mounted);}
  closures.set(crate.manifest,files);return files;
 };
 const members=new Map<string,string>();
 const index=():ReadonlyMap<string,string>=>{
  if(members.size)return members;
  for(const [path,text] of spaces){
   const home=posix.dirname(path),table=(ports.toml??((value:string)=>Bun.TOML.parse(value)))(text) as {workspace?:{members?:string[];dependencies?:Record<string,{path?:string}>}};
   const folders=[...table.workspace?.members??[],...Object.values(table.workspace?.dependencies??{}).flatMap(row=>typeof row?.path==="string"?[row.path]:[])];
   for(const folder of folders){const manifest=posix.join(home,folder,limits.lock.manifest),name=manifestAt(manifest)?.name;if(name!==undefined)members.set(name,manifest);}
  }
  return members;
 };
 const indexedCrates=new Map<string,LimitsCrateV1|undefined>();
 const crateNamed=(name:string):LimitsCrateV1|undefined=>{
  const manifest=index().get(name);
  if(manifest===undefined)return undefined;
  if(!indexedCrates.has(manifest))indexedCrates.set(manifest,limitsCratesOfV1(root,posix.dirname(manifest),ports,limits).find(one=>one.manifest===manifest));
  return indexedCrates.get(manifest);
 };
 const mounting=(path:string):readonly LimitsCrateV1[]=>{
  const targets=[...index()].flatMap(([name,manifest])=>manifestAt(manifest)!.targets.map(target=>({name,directory:posix.dirname(posix.join(posix.dirname(manifest),target))+"/"}))),tried=new Set<string>();
  for(let above=posix.dirname(path);tried.size<limits.references.maximumDependants;above=posix.dirname(above)){
   const near=targets.filter(one=>(above==="."||one.directory.startsWith(above+"/"))&&!tried.has(one.name)).slice(0,limits.references.maximumDependants-tried.size);
   const holding=near.flatMap(one=>{tried.add(one.name);const crate=crateNamed(one.name);return crate!==undefined&&closure(crate).has(path)?[crate]:[];});
   if(holding.length||above===".")return holding;
  }
  return [];
 };
 const owners=new Map<string,LimitsCrateV1>();
 for(const path of paths){
  const manifest=posix.basename(path)===limits.lock.manifest;
  if(!manifest&&!path.endsWith(".rs"))continue;
  const candidates=limitsCratesOfV1(root,path,ports,limits);
  let holding=manifest?candidates.filter(crate=>crate.manifest===path):candidates.filter(crate=>closure(crate).has(path));
  if(!holding.length&&!manifest&&isFile(path))holding=[...mounting(path)];
  for(const crate of holding.length?holding:isFile(path)||manifest?[]:candidates.slice(0,1))owners.set(crate.name,crate);
 }
 const findings:ReferenceFindingV1[]=[],reported=new Set<string>();
 const report=(finding:ReferenceFindingV1):void=>{const key=[finding.code,finding.file,finding.item].join(" ");if(!reported.has(key)){reported.add(key);findings.push(finding);}};
 const known=new Map<string,Readonly<{bound:Set<string>;opaque:boolean}>>();
 const names=(crate:LimitsCrateV1,seen=new Set<string>()):Readonly<{bound:Set<string>;opaque:boolean}>=>{
  const stored=known.get(crate.manifest);
  if(stored!==undefined)return stored;
  seen.add(crate.name);
  const bound=new Set<string>(),globs=new Set<string>();
  let opaque=false;
  for(const file of closure(crate)){const {facts}=read(file)!;for(const name of facts.bound)bound.add(name);for(const name of facts.globs)globs.add(name);opaque||=facts.opaque;}
  for(const glob of globs){
   const other=crateNamed(packages.get(glob)??"");
   if(other===undefined||seen.has(other.name))continue;
   const below=names(other,seen);
   for(const name of below.bound)bound.add(name);
   opaque||=below.opaque;
  }
  const found={bound,opaque};
  known.set(crate.manifest,found);return found;
 };
 const reachable=(crate:LimitsCrateV1,name:string):boolean=>{
  const own=names(crate);
  if(own.opaque||own.bound.has(name))return true;
  return (manifestAt(crate.manifest)?.dependencies??[]).some(row=>{
   const other=crateNamed(row.package??row.key);
   if(other===undefined)return false;
   const below=names(other);
   return below.opaque||below.bound.has(name);
  });
 };
 const declared=(manifest:RustManifestV1,own:string):ReadonlySet<string>=>new Set([own,...manifest.dependencies.flatMap(row=>[row.key,...row.package===undefined?[]:[row.package]])].map(name=>name.replace(/-/gu,"_")));
 for(const crate of owners.values()){
  let top=posix.dirname(crate.manifest);
  while(true){const path=posix.join(top,limits.lock.manifest);if(manifestAt(path)?.isWorkspace){workspace(path);break;}if(top==="."||top==="")break;top=posix.dirname(top);}
  const manifest=manifestAt(crate.manifest);
  if(manifest===undefined)continue;
  const have=new Set([...declared(manifest,crate.name),...[...closure(crate)].flatMap(file=>[...read(file)!.facts.aliases])]);
  for(const file of [...closure(crate)].sort()){
   const {facts}=read(file)!;
   for(const [name,line] of facts.crates)if(packages.has(name)&&!have.has(name))report({code:"crate-undeclared",file,item:name,line,detail:{crate:crate.name,manifest:crate.manifest}});
   for(const one of facts.duplicates)report({code:"name-duplicate",file,item:one.name,line:one.line,detail:{crate:crate.name}});
   for(const [name,line] of facts.calls)if(!PRELUDE.has(name)&&!reachable(crate,name))report({code:"function-undefined",file,item:name,line,detail:{crate:crate.name}});
  }
 }
 const targets=new Map([...owners.values()].map(crate=>[crate.name.replace(/-/gu,"_"),crate]));
 const dependants=targets.size===0?[]:[...index()].filter(([name,manifest])=>!owners.has(name)&&manifestAt(manifest)!.dependencies.some(row=>targets.has((row.package??row.key).replace(/-/gu,"_")))).sort((a,b)=>a[0]<b[0]?-1:1);
 for(const [name,manifest] of dependants.slice(0,limits.references.maximumDependants)){
  const crate=limitsCratesOfV1(root,posix.dirname(manifest),ports,limits).find(one=>one.manifest===manifest);
  if(crate===undefined)continue;
  for(const file of closure(crate))for(const call of read(file)!.facts.qualified){
   const target=targets.get(call.crate);
   if(target===undefined)continue;
   if(!reachable(target,call.name))report({code:"function-removed",file,item:call.name,line:call.line,detail:{crate:target.name,dependant:name}});
  }
 }
 const sources=[...new Set([...owners.values()].flatMap(crate=>[...closure(crate)]))];
 const modulePaths=sources.flatMap(file=>missing.get(file)??[]).sort((a,b)=>a.file<b.file?-1:a.file>b.file?1:a.line-b.line);
 return {sources,modulePaths,findings:findings.sort((a,b)=>a.file<b.file?-1:a.file>b.file?1:a.line-b.line),dependants:Math.min(dependants.length,limits.references.maximumDependants),unread:Math.max(0,dependants.length-limits.references.maximumDependants)};
}
