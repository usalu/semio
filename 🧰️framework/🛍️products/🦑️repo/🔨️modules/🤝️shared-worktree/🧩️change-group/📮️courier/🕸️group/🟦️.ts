/** 🕸️ Files that were never sent go only as whole bodies of work: what a file refers to by a relative reference goes with it, a target that is nowhere keeps the whole group back, and work that nothing refers to waits for its author.
 * Pure: the references are read by the closure's reader, the worker's files and live are asked through ports.
 * @see ../🟦️.ts
 * @see ../../../🧩️missing-half/🟦️.ts `referencesV1` */
import {defaultTargetsV1,referencesV1,type SourceFactsV1} from "../../../🧩️missing-half/🟦️.ts";

export type CourierExpansionV1=Readonly<{added:ReadonlyMap<string,Uint8Array>;links:ReadonlyMap<string,readonly string[]>;external:ReadonlyMap<string,readonly string[]>;missing:ReadonlyMap<string,readonly string[]>;unknown:ReadonlySet<string>;over:ReadonlySet<string>}>;
export type CourierGroupV1=Readonly<{files:readonly string[];added:readonly string[];verdict:"take"|"half"|"ask-author"|"blocked"|"wait";reason:string;missing:readonly string[]}>;
export type CourierExpandPortsV1=Readonly<{facts:SourceFactsV1;live(path:string):string|undefined;fetch(paths:readonly string[]):Promise<ReadonlyMap<string,Uint8Array|null>>}>;
export type CourierLimitsV1=Readonly<{files:number;bytes:number}>;

const CODE=/\.(?:ts|tsx|mts|js|mjs|rs)$|(?:^|\/)Cargo\.toml$/u;
const TEST=/(?:^|\/)(?:🧪️|🧫️)|\.test\.[a-z]+$/u;
const forms=(path:string):readonly string[]=>/\.[A-Za-z0-9]+$/u.test(path.slice(path.lastIndexOf("/")+1))?[path,...path.endsWith(".js")?[`${path.slice(0,-3)}.ts`]:[]]:[`${path}.ts`,`${path}.tsx`,`${path}.js`,`${path}/index.ts`,`${path}/🟦️.ts`,path];
const twin=(path:string):string|undefined=>path.endsWith("/mod.rs")?`${path.slice(0,-7)}.rs`:path.endsWith(".rs")?`${path.slice(0,-3)}/mod.rs`:undefined;

/** 🧲️ Follows the references of the files: a target on live is external, one among the files or fetched from their machine is linked, one that machine does not have is missing, one it cannot say about is unknown. Fetching stops at the limits. */
export async function courierExpandV1(files:ReadonlyMap<string,Uint8Array>,ports:CourierExpandPortsV1,limits:CourierLimitsV1):Promise<CourierExpansionV1>{
 const all=new Map(files),added=new Map<string,Uint8Array>(),links=new Map<string,string[]>(),external=new Map<string,string[]>(),missing=new Map<string,string[]>(),unknown=new Set<string>(),over=new Set<string>(),gone=new Set<string>();
 const text=(path:string):string|undefined=>{const bytes=all.get(path);return bytes===undefined?ports.live(path):Buffer.from(bytes).toString("utf8");},view={text:(path:string)=>text(path)??""};
 const push=(map:Map<string,string[]>,key:string,value:string):void=>{(map.get(key)??map.set(key,[]).get(key)!).push(value);};
 let size=[...files.values()].reduce((sum,bytes)=>sum+bytes.length,0);
 for(let queue=[...files.keys()].sort();queue.length>0;){
  const wanted=new Map<string,readonly string[]>();
  for(const path of queue)if(CODE.test(path))wanted.set(path,referencesV1(path,text(path)!,view,ports.facts).filter(target=>target!==path));
  const asked=[...new Set([...wanted.values()].flat().flatMap(forms))].filter(path=>!all.has(path)&&!gone.has(path)&&ports.live(path)===undefined);
  const found=asked.length===0?new Map<string,Uint8Array|null>():await ports.fetch(asked);
  queue=[];
  for(const[path,targets]of wanted)for(const target of targets){
   const options=forms(target),optional=defaultTargetsV1(path,text(path)!).includes(target);
   if(options.some(option=>!all.has(option)&&ports.live(option)!==undefined)){push(external,path,options.find(option=>ports.live(option)!==undefined)!);continue;}
   let hit=options.find(option=>all.has(option));
   if(hit===undefined)for(const option of options){
    const bytes=found.get(option);
    if(!bytes)continue;
    if(all.size>=limits.files||size+bytes.length>limits.bytes){over.add(path);hit="";break;}
    all.set(option,bytes);added.set(option,bytes);size+=bytes.length;queue.push(option);hit=option;break;
   }
   if(hit==="")continue;
   if(hit!==undefined){push(links,path,hit);continue;}
   for(const option of options)if(found.get(option)===null)gone.add(option);
   if(optional)continue;
   const other=twin(target);
   if(other!==undefined&&(all.has(other)||ports.live(other)!==undefined||found.get(other)))continue;
   if(options.some(option=>found.get(option)===undefined&&!gone.has(option)))unknown.add(path);
   else push(missing,path,target);
  }
 }
 return{added,links,external,missing,unknown,over};
}

/** 👥️ The groups of files that refer to each other, each with its verdict. `blocked` says why a file may not go on its own, `referred` which paths a live file or a changed file of the same machine refers to, `siblings` the file names of the folders beside one on live. */
export function courierGroupsV1(paths:readonly string[],expansion:CourierExpansionV1,ports:Readonly<{blocked(path:string):string|undefined;referred(path:string,group:ReadonlySet<string>):boolean;siblings(folder:string):readonly ReadonlySet<string>[]}>):readonly CourierGroupV1[]{
 const all=[...new Set([...paths,...expansion.added.keys()])].sort(),parent=new Map<string,string>(),find=(path:string):string=>{let top=path;while(parent.has(top))top=parent.get(top)!;return top;};
 const join=(left:string,right:string):void=>{const a=find(left),b=find(right);if(a!==b)parent.set(a,b);};
 for(const[path,targets]of expansion.links)for(const target of targets)join(path,target);
 const linked=new Set([...expansion.links].flatMap(([path,targets])=>targets.length===0?[]:[path,...targets])),data=(path:string):boolean=>!CODE.test(path)&&!linked.has(path)&&!expansion.missing.has(path);
 const folderOf=(path:string):string=>path.slice(0,path.lastIndexOf("/")),first=new Map<string,string>();
 for(const path of all)if(data(path)&&!ports.referred(path,new Set([path]))){const held=first.get(folderOf(path));if(held===undefined)first.set(folderOf(path),path);else join(path,held);}
 const groups=new Map<string,string[]>();
 for(const path of all)(groups.get(find(path))??groups.set(find(path),[]).get(find(path))!).push(path);
 return [...groups.values()].map(members=>{
  const own=new Set(members),ordered:string[]=[],seen=new Set<string>();
  const visit=(path:string):void=>{if(seen.has(path))return;seen.add(path);for(const target of expansion.links.get(path)??[])visit(target);ordered.push(path);};
  for(const path of members)visit(path);
  const missing=[...new Set(members.flatMap(path=>expansion.missing.get(path)??[]))].sort();
  const say=(verdict:CourierGroupV1["verdict"],reason:string):CourierGroupV1=>({files:ordered,added:ordered.filter(path=>expansion.added.has(path)),verdict,reason,missing});
  const stuck=members.find(path=>ports.blocked(path)!==undefined);
  if(stuck!==undefined)return say("blocked",`${stuck}: ${ports.blocked(stuck)}`);
  if(missing.length>0)return say("half",`missing ${missing.slice(0,3).join(", ")}${missing.length>3?` and ${missing.length-3} more`:""}`);
  if(members.some(path=>expansion.over.has(path)))return say("half","above the group limit");
  if(members.some(path=>expansion.unknown.has(path)))return say("wait","the machine does not say what it has");
  if(members.some(path=>ports.referred(path,own)))return say("take","referred to");
  if(members.every(path=>TEST.test(path))&&members.some(path=>(expansion.external.get(path)??[]).some(target=>!TEST.test(target))))return say("take","tests beside a live source");
  if(members.every(data)){
   const beside=ports.siblings(folderOf(members[0]!));
   if(2*beside.filter(names=>members.every(path=>names.has(path.slice(path.lastIndexOf("/")+1)))).length>beside.length)return say("take","data like its sibling folders");
  }
  return say("ask-author","nothing refers to it");
 });
}
