/** 🧰️ The tool check of a change set: whether the builder of the repo tools can still take the tree with the set on top. Only the members it reaches are walked, and from them only files that are new to the last good tools. All findings come at once. Every rule about references, parsing, loading, exports and schema definitions is the builder's own; what a load would throw on is evaluated (`🧮️members`), all behind `ToolPortsV1`.
 * @see ./🧬️schema/🔣️.json
 * @see ./🏃️run/🟦️.ts `runToolCheckV1`, the call for other code */
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import texts from "./📖️texts/🔣️.json" with {type:"json"};

/** 📏️ The policy of the tool check: it never expires into `unchecked`. */
export const TOOL_CHECK_POLICY_V1=Object.freeze(schema.definitions.Policy.const);
/** 🏷️ What the builder would refuse, or what would throw while the tools load. */
export type ToolKindV1="missing-target"|"unloadable-kind"|"parse"|"missing-export"|"missing-definition"|"missing-member"|"undeclared-site";
/** 🐛️ A fault as the walk meets it: the file to repair, its line and what it points at. */
export type ToolFaultV1=Readonly<{kind:ToolKindV1;path:string;line:number;target:string|null;reason:string}>;
/** 🐞️ One finding, with whether its importer and its target are among the given members, the chain of references from a given member to it, its length, and the newly followed or unloadable file it lies behind. */
export type ToolFindingV1=ToolFaultV1&Readonly<{importerGiven:boolean;targetGiven:boolean;distance:number;chain:readonly string[];branch:string|null}>;
/** 🔗️ One literal reference of a source; `lenient` ones the builder skips when absent. */
export type ToolRefV1=Readonly<{specifier:string;line:number;lenient:boolean;dynamic:boolean}>;
/** 🎯️ Where a reference leads: a file of the checkout, nothing the check follows, or a file nobody has. */
export type ToolTargetV1=Readonly<{kind:"file"|"absent";path:string}>|Readonly<{kind:"outside"}>;
/** 🗒️ One row of a builder check. */
export type ToolRowV1=Readonly<{path:string;line:number;message:string}>;
/** 📄️ One source as the builder's checks read it. */
export type ToolSourceV1=Readonly<{path:string;bytes:()=>Buffer}>;
/** 🌳️ The tree as the others will have it: live plus the set. */
export type ToolViewV1=Readonly<{read(path:string):Uint8Array|undefined}>;
/** 🗂️ The file list of the last good tools, over all entries. */
export type ToolReachV1=Readonly<{has(path:string):boolean;importers(path:string):readonly string[];unchanged(path:string,bytes:Uint8Array):boolean}>;
/** 🔌️ The builder's own functions. */
export type ToolPortsV1=Readonly<{
 references(path:string,text:string):readonly ToolRefV1[];
 resolve(reference:ToolRefV1,importer:string):Promise<ToolTargetV1>;
 site(path:string,bytes:Uint8Array):string|undefined;
 syntax(files:readonly ToolSourceV1[]):readonly ToolRowV1[];
 compile(files:readonly ToolSourceV1[]):Promise<readonly ToolRowV1[]>;
 exports(files:readonly ToolSourceV1[],checked:readonly ToolSourceV1[]):readonly ToolRowV1[];
 schemas(files:readonly ToolSourceV1[],checked:readonly ToolSourceV1[]):readonly ToolRowV1[];
 stars(path:string,text:string):readonly string[];
 members(checked:readonly ToolSourceV1[],target:(path:string,specifier:string)=>string|undefined,signal?:AbortSignal):readonly (ToolFaultV1&Readonly<{name:string|null}>)[];
}>;

/** 🗣️ One text of the tool check with its placeholders filled. */
export function toolTextV1(key:keyof typeof texts,language:"en"|"de",values:Readonly<Record<string,string|number>>={}):string{
 return texts[key][language].replace(/\{(\w+)\}/gu,(_,name:string)=>String(values[name]??`{${name}}`));
}

/** 🚦️ Red holds, whatever the time; only a release by hand that names a reason passes findings. */
export function toolVerdictV1(findings:number,release:string|null=null):Readonly<{kind:"passed"|"red";reason:"passed"|"red"|"byHand"}>{
 if(findings===0)return {kind:"passed",reason:"passed"};
 return release!==null&&release.trim()!==""?{kind:"passed",reason:"byHand"}:{kind:"red",reason:"red"};
}

/** 🪞️ Marks what the tree without the set already has: a finding of `onLive` with the same kind, file and target (and, for a missing export, definition or member, the same text), whatever its line. */
export function toolAlreadyOnLiveV1<T extends ToolFaultV1>(findings:readonly T[],onLive:readonly ToolFaultV1[]):readonly (T&Readonly<{alreadyOnLive:boolean}>)[]{
 const key=(row:ToolFaultV1):string=>[row.kind,row.path,row.target??"",row.kind.startsWith("missing-")&&row.kind!=="missing-target"?row.reason:""].join("\0"),known=new Set(onLive.map(key));
 return findings.map(row=>({...row,alreadyOnLive:known.has(key(row))}));
}

/** 🌿️ One line per branch, in the order of the findings: the first finding of a branch with the number of those behind it; a finding of no branch stands alone. */
export function toolFoldV1<T extends ToolFindingV1>(findings:readonly T[]):readonly Readonly<{head:T;behind:number}>[]{
 const rows:{head:T;behind:number}[]=[],branches=new Map<string,{head:T;behind:number}>();
 for(const head of findings){
  const held=head.branch===null?undefined:branches.get(head.branch);
  if(held!==undefined){held.behind++;continue;}
  const row={head,behind:0};
  rows.push(row);
  if(head.branch!==null)branches.set(head.branch,row);
 }
 return rows;
}

/** 🔎️ Walks the reached members that differ from the last good tools and everything new they name, then asks the builder's checks about all of it at once. A check that cannot run throws: the set has then not passed. */
export async function toolCheckV1(members:readonly string[],view:ToolViewV1,reach:ToolReachV1,ports:ToolPortsV1,signal?:AbortSignal):Promise<Readonly<{findings:readonly ToolFindingV1[];examined:readonly string[]}>>{
 const given=new Set(members),own=new Set(members.filter(path=>{const bytes=view.read(path);return bytes===undefined||!reach.unchanged(path,bytes);}));
 const sources=new Map<string,ToolSourceV1>(),named=new Map<string,{specifier:string;target:string}[]>(),via=new Map<string,Readonly<{path:string;line:number}>>(),parents=new Map<string,string>(),findings:ToolFaultV1[]=[],refused=new Map<string,ToolRowV1>();
 const sourceOf=(path:string):ToolSourceV1|undefined=>{const bytes=view.read(path);if(bytes===undefined)return undefined;const buffer=Buffer.from(bytes);return {path,bytes:()=>buffer};};
 const remember=(path:string,specifier:string,target:string):void=>{(named.get(path)??named.set(path,[]).get(path)!).push({specifier,target});};
 const queue=[...own].sort().flatMap(path=>view.read(path)===undefined?reach.importers(path):reach.has(path)?[path]:[]),queued=new Set(queue),seen=new Set<string>();
 while(queue.length){
  signal?.throwIfAborted();
  const path=queue.shift()!;
  if(seen.has(path))continue;
  seen.add(path);
  const source=sourceOf(path);
  if(source===undefined)continue;
  const text=source.bytes().toString("utf8");
  if(path.endsWith(".json")){try{JSON.parse(text);}catch(error){findings.push({kind:"parse",path,line:0,target:null,reason:String((error as Error).message)});}continue;}
  sources.set(path,source);
  let references:readonly ToolRefV1[];
  try{references=ports.references(path,text);}catch(error){refused.set(path,{path,line:0,message:String((error as Error).message)});continue;}
  const site=ports.site(path,source.bytes());
  if(site!==undefined)findings.push({kind:"undeclared-site",path,line:Number(/:(\d+) \(/u.exec(site)?.[1]??0),target:null,reason:site});
  for(const reference of references){
   const target=await ports.resolve(reference,path);
   if(target.kind==="outside")continue;
   if(target.kind==="absent"){if(!reference.lenient)findings.push({kind:"missing-target",path,line:reference.line,target:target.path,reason:reference.specifier});continue;}
   remember(path,reference.specifier,target.path);
   if(own.has(target.path)||!reach.has(target.path)){
    if(!via.has(target.path))via.set(target.path,{path,line:reference.line});
    if(!queued.has(target.path)){queued.add(target.path);if(!given.has(target.path))parents.set(target.path,path);queue.push(target.path);}
   }
  }
 }
 signal?.throwIfAborted();
 const parsed=new Map(ports.syntax([...sources.values()]).map(row=>[row.path,row]));
 for(const row of await ports.compile([...sources.values()].filter(source=>!parsed.has(source.path))))if(!refused.has(row.path))refused.set(row.path,row);
 for(const row of parsed.values())findings.push({kind:"parse",path:row.path,line:row.line,target:null,reason:row.message});
 for(const row of refused.values()){
  if(parsed.has(row.path))continue;
  const from=via.get(row.path);
  findings.push({kind:"unloadable-kind",path:from?.path??row.path,line:from?.line??row.line,target:from===undefined?null:row.path,reason:row.message});
 }
 const checked=new Map(sources),files=new Map(sources),add=(into:Map<string,ToolSourceV1>,path:string):void=>{const source=into.get(path)??files.get(path)??sourceOf(path);if(source!==undefined)into.set(path,source);};
 const followed=[...own],climbed=new Set(followed);
 while(followed.length){
  const member=followed.shift()!;
  for(const importer of reach.importers(member)){
   signal?.throwIfAborted();
   if(!checked.has(importer)){
    add(checked,importer);
    const source=checked.get(importer);
    if(source===undefined)continue;
    files.set(importer,source);
    try{for(const reference of ports.references(importer,source.bytes().toString("utf8"))){const target=await ports.resolve(reference,importer);if(target.kind==="file")remember(importer,reference.specifier,target.path);}}catch{}
   }
   const barrel=checked.get(importer)!;
   if(!climbed.has(importer)&&ports.stars(importer,barrel.bytes().toString("utf8")).some(specifier=>named.get(importer)?.some(item=>item.specifier===specifier&&item.target===member))){climbed.add(importer);followed.push(importer);}
  }
 }
 for(const path of checked.keys())for(const row of named.get(path)??[])add(files,row.target);
 const targetOf=(row:ToolRowV1,text:string):string|null=>(named.get(row.path)??[]).filter(item=>row.message.includes(item[text==="target"?"target":"specifier"])).sort((left,right)=>right.specifier.length-left.specifier.length)[0]?.target??null;
 const exported=ports.exports([...files.values()],[...checked.values()]);
 for(const row of exported)findings.push({kind:"missing-export",path:row.path,line:row.line,target:targetOf(row,"specifier"),reason:row.message});
 const evaluated=ports.members([...checked.values()].filter(source=>!parsed.has(source.path)),(path,specifier)=>named.get(path)?.find(item=>item.specifier===specifier)?.target,signal);
 for(const {name,...row} of evaluated)if(row.kind!=="missing-export"||!exported.some(other=>other.path===row.path&&targetOf(other,"specifier")===row.target&&new RegExp(`(?<![\\w$])${name!.replace(/\$/gu,"\\$")}(?![\\w$])`,"u").test(other.message.replaceAll(row.target!,""))))findings.push(row);
 for(const row of ports.schemas([...files.values()],[...checked.values()])){
  const target=targetOf(row,"target");
  if(!evaluated.some(other=>other.kind==="missing-member"&&other.path===row.path&&other.line===row.line&&other.target===target))findings.push({kind:"missing-definition",path:row.path,line:row.line,target,reason:row.message});
 }
 const outside=(path:string):boolean=>!given.has(path)&&(!reach.has(path)||refused.has(path));
 const placed=(row:ToolFaultV1):ToolFindingV1=>{
  const chain=[row.path];
  for(let at=parents.get(row.path);at!==undefined;at=parents.get(at))chain.unshift(at);
  if(chain.length===1&&!given.has(row.path)&&row.target!==null&&given.has(row.target)&&!seen.has(row.path))chain.unshift(row.target);
  const behind=chain.find(outside)??(row.kind!=="missing-target"&&row.target!==null&&outside(row.target)?row.target:null);
  return {...row,importerGiven:given.has(row.path),targetGiven:row.target!==null&&given.has(row.target),distance:chain.length-1,chain:row.kind==="unloadable-kind"&&row.target!==null?[...chain,row.target]:chain,branch:behind};
 };
 const key=(row:ToolFindingV1):string=>`${String(row.distance).padStart(6,"0")}\0${row.path}\0${String(row.line).padStart(8,"0")}\0${row.kind}\0${row.target??""}`;
 return {findings:findings.map(placed).sort((left,right)=>key(left)<key(right)?-1:key(left)>key(right)?1:0),examined:[...checked.keys()].sort()};
}
