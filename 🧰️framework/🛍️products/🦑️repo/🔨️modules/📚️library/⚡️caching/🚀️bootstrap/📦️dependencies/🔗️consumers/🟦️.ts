import {createHash,randomBytes} from "node:crypto";
import {lstatSync,mkdirSync,readFileSync,readdirSync,readlinkSync,realpathSync,renameSync,rmSync,statSync,unlinkSync,writeFileSync} from "node:fs";
import {dirname,isAbsolute,join,relative,resolve,sep} from "node:path";
import {compileJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import { refuseCachingV1 } from "../../../📖️texts/🟦️.ts";

/** 🔗️ The closed rules of the consumer registry: which directory of the store holds it, how a consumer is named and the bounds of one record.
 * @see ./🧬️schema/🔣️.json */
export const dependencyConsumerProtocolV1=schema.$defs.Protocol.const;
/** 🧹️ The sweep policy of the consumer registry, kept outside the closed protocol so that tuning it never drifts the namespace declaration compiled into the installed launcher.
 * @see ./🧬️schema/🔣️.json */
export const dependencyConsumerSweepV1=schema.$defs.Sweep.const;
const protocol=dependencyConsumerProtocolV1,sweep=dependencyConsumerSweepV1,KEY=new RegExp(schema.$defs.Key.pattern,"u"),consumerSchema=compileJsonSchemaSubset(schema.$defs.Consumer as never,schema as never);

export type DependencyConsumerRowV1=Readonly<{scope:string;generation:string;links:readonly string[]}>;
export type DependencyConsumerV1=Readonly<{version:1;purpose:"dependency-consumer";root:string;atMs:number;rows:readonly DependencyConsumerRowV1[]}>;
export type DependencyConsumerObservationV1=Readonly<{id:string;root:"present"|"absent"|"unknown";rows:readonly Readonly<{scope:string;generation:string;targets:readonly (string|null)[]}>[]}>;
export type DependencyConsumerPinsV1=Readonly<{bound:readonly string[];dead:readonly string[];consumers:readonly Readonly<{id:string;keys:readonly string[]}>[]}>;
export type DependencyBindingV1=Readonly<{sourceDirectory:string;targetDirectory:string}>;

const compare=(left:string,right:string):number=>left<right?-1:left>right?1:0;

/** 🏷️ Names one consumer, a checkout or snapshot lane root, by the first digits of the digest of its absolute path. */
export function dependencyConsumerIdV1(root:string):string{
 if(typeof root!=="string"||!isAbsolute(root)||root.length>256||root.includes("\0"))throw refuseCachingV1("invalid","bootstrap.bounded-absolute-consumer-root-required");
 return createHash("sha256").update(root).digest("hex").slice(0,protocol.idUnits);
}

/** 🧭️ Names the virtual root every ready receipt of a store binds its Source links to: a generation describes what it provides, never the checkout that links it, so any root of the store may share it. The directory is never created. */
export function dependencyConsumerNeutralRootV1(storeRoot:string):string{return join(resolve(storeRoot),protocol.directory,protocol.neutralRoot);}

const within=(root:string,path:string):string|undefined=>{const child=relative(root,path);return child!==".."&&!child.startsWith(".."+sep)&&!isAbsolute(child)?child:undefined;};

/** 🪞️ Rebases the Source links of one binding set from a real checkout onto the neutral root of the store, so the receipt that carries them is identical for every consumer. */
export function neutralizeDependencyBindingsV1<T extends DependencyBindingV1>(bindings:readonly T[],workspace:string,storeRoot:string):readonly T[]{
 const neutral=dependencyConsumerNeutralRootV1(storeRoot);
 return Object.freeze(bindings.map(row=>{const child=within(resolve(workspace),row.sourceDirectory);if(child===undefined||child==="")throw refuseCachingV1("invalid","bootstrap.source-binding-inside-its-checkout-required");return Object.freeze({...row,sourceDirectory:join(neutral,child)});}));
}

/** 🏠️ Rebases the neutral Source links of a receipt onto one real checkout; a link outside the neutral root stays as it is. */
export function resolveDependencyBindingsV1<T extends DependencyBindingV1>(bindings:readonly T[],workspace:string,storeRoot:string):readonly T[]{
 const neutral=dependencyConsumerNeutralRootV1(storeRoot);
 return Object.freeze(bindings.map(row=>{const child=within(neutral,row.sourceDirectory);return child===undefined||child===""?row:Object.freeze({...row,sourceDirectory:join(resolve(workspace),child)});}));
}

/** 🧪️ Tells whether every Source link of a receipt is rooted at the neutral root of the store, however the store path is spelled (as given or as its physical path); a receipt of an older shape binds one checkout and is never reused by another. */
export function dependencyBindingsNeutralV1(bindings:readonly DependencyBindingV1[],storeRoot:string):boolean{
 const roots=[dependencyConsumerNeutralRootV1(storeRoot)];try{roots.push(dependencyConsumerNeutralRootV1(realpathSync(storeRoot)));}catch{}
 return bindings.length>0&&bindings.every(row=>typeof row?.sourceDirectory==="string"&&roots.some(root=>{const child=within(root,row.sourceDirectory);return child!==undefined&&child!=="";}));
}

/** 📍️ Recovers the checkout root and the store root from the first binding of a scope: the link sits `scope` levels below the checkout and the target three levels below the store (`j/<prefix>/node_modules`). */
export function dependencyBindingRootsV1(scope:string,first:DependencyBindingV1):Readonly<{workspace:string;storeRoot:string}>{
 let workspace=dirname(first.sourceDirectory);for(const part of scope==="."?[]:scope.split("/")){if(part==="")throw refuseCachingV1("invalid","bootstrap.canonical-scope-required");workspace=dirname(workspace);}
 return Object.freeze({workspace,storeRoot:dirname(dirname(dirname(first.targetDirectory)))});
}

/** 🧮️ Decides what every consumer pins and which consumers are dead: a consumer whose root is gone pins nothing, a consumer whose root exists but none of whose recorded links resolves into the store any more (every link removed, replaced or dangling) holds no binding and pins nothing either, every other one pins the generation each of its rows names and every generation that one of its links resolves into. Pure; the Python oracle of the tests agrees.
 * @see ./🧪️tests/🐍️.py */
export function planDependencyConsumerPinsV1(observations:readonly DependencyConsumerObservationV1[]):DependencyConsumerPinsV1{
 const bound=new Set<string>(),dead:string[]=[],consumers:{id:string;keys:readonly string[]}[]=[];
 for(const row of observations){
  if(row.root==="absent"){dead.push(row.id);continue;}
  const keys=new Set<string>(),unbound=row.root==="present"&&row.rows.length>0&&row.rows.every(item=>item.targets.length>0&&item.targets.every(target=>target===null));
  if(!unbound)for(const item of row.rows){keys.add(item.generation.slice(0,protocol.idUnits));for(const target of item.targets)if(target!==null)keys.add(target);}
  for(const key of keys)bound.add(key);
  consumers.push({id:row.id,keys:[...keys].sort(compare)});
 }
 return Object.freeze({bound:Object.freeze([...bound].sort(compare)),dead:Object.freeze(dead.sort(compare)),consumers:Object.freeze(consumers.sort((left,right)=>compare(left.id,right.id)))});
}

const directoryOf=(storeRoot:string):string=>join(storeRoot,protocol.directory);

/** 📖️ Reads every consumer record of the store: `absent` while the registry was never written, `unreadable` as soon as one record cannot be proven well formed (then nothing is known to be unbound). */
export function readDependencyConsumersV1(storeRoot:string):Readonly<{status:"absent"|"ok"|"unreadable";consumers:readonly Readonly<{id:string;value:DependencyConsumerV1}>[]}>{
 let names:string[];
 try{names=readdirSync(directoryOf(storeRoot)).filter(name=>name.endsWith(protocol.suffix)).sort();}catch(error){return {status:(error as NodeJS.ErrnoException).code==="ENOENT"?"absent":"unreadable",consumers:[]};}
 if(names.length>protocol.maximumConsumers)return {status:"unreadable",consumers:[]};
 const consumers:{id:string;value:DependencyConsumerV1}[]=[];
 for(const name of names){
  try{
   const path=join(directoryOf(storeRoot),name),facts=lstatSync(path);
   if(!facts.isFile()||facts.size>protocol.maximumBytes)return {status:"unreadable",consumers:[]};
   const value=JSON.parse(readFileSync(path,"utf8")) as DependencyConsumerV1;
   if(consumerSchema.validate(value).length||dependencyConsumerIdV1(value.root)+protocol.suffix!==name)return {status:"unreadable",consumers:[]};
   consumers.push({id:name.slice(0,protocol.idUnits),value});
  }catch{return {status:"unreadable",consumers:[]};}
 }
 return {status:"ok",consumers};
}

const absent=(error:unknown):boolean=>{const code=(error as NodeJS.ErrnoException)?.code;return code==="ENOENT"||code==="ENOTDIR";};

/** 👁️ Looks at the physical facts one consumer's pins depend on: whether its root exists and which generation of the store each recorded link resolves into. */
export function observeDependencyConsumerV1(storeRoot:string,id:string,consumer:DependencyConsumerV1):DependencyConsumerObservationV1{
 let root:"present"|"absent"|"unknown"="present";
 try{lstatSync(consumer.root);}catch(error){root=absent(error)?"absent":"unknown";}
 const generations=resolve(storeRoot,"j"),bases=[generations];try{bases.push(realpathSync(generations));}catch{}
 const keyOf=(target:string):string|null=>{for(const base of bases){const child=within(base,target);if(child){const name=child.split(sep)[0]!;if(KEY.test(name))return name;}}return null;};
 const target=(link:string):string|null=>{
  const path=join(consumer.root,...link.split("/"));
  try{if(!lstatSync(path).isSymbolicLink())return null;}catch{return null;}
  try{const key=keyOf(resolve(dirname(path),readlinkSync(path)));if(key!==null)return key;}catch{}
  try{return keyOf(realpathSync(path));}catch{return null;}
 };
 return Object.freeze({id,root,rows:Object.freeze(consumer.rows.map(row=>Object.freeze({scope:row.scope,generation:row.generation,targets:Object.freeze(root==="absent"?[]:row.links.map(target))})))});
}

/** 🤝️ Names the generations a generation borrows from: the generations that the top-level entries of its `node_modules` (and of its scope folders) link into, other than itself. An unreadable generation borrows nothing known. */
export function dependencyGenerationProvidersV1(storeRoot:string,key:string):readonly string[]{
 const generations=resolve(storeRoot,"j"),bases=[generations];try{bases.push(realpathSync(generations));}catch{}
 const modules=join(generations,key,"node_modules"),found=new Set<string>(),visit=(path:string):void=>{
  try{if(!lstatSync(path).isSymbolicLink())return;const target=resolve(dirname(path),readlinkSync(path));for(const base of bases){const child=within(base,target);if(child){const name=child.split(sep)[0]!;if(KEY.test(name)&&name!==key)found.add(name);return;}}}catch{}
 };
 let names:string[];try{names=readdirSync(modules);}catch{return [];}
 for(const name of names){if(name.startsWith("."))continue;const path=join(modules,name);if(name.startsWith("@")){try{for(const child of readdirSync(path))visit(join(path,child));}catch{}}else visit(path);}
 return Object.freeze([...found].sort(compare));
}

/** 📌️ Reads what every consumer of the store pins, together with every provider generation that a pinned generation borrows from, transitively (an alias of a retained generation must never be left dangling by the collection of its provider); `undefined` when a record cannot be read, because then nothing is known to be unused. */
export function readDependencyConsumerPinsV1(storeRoot:string):DependencyConsumerPinsV1|undefined{
 const registry=readDependencyConsumersV1(storeRoot);
 if(registry.status==="unreadable")return undefined;
 const plan=planDependencyConsumerPinsV1(registry.consumers.map(row=>observeDependencyConsumerV1(storeRoot,row.id,row.value))),closure=new Set(plan.bound),pending=[...plan.bound];
 while(pending.length)for(const provider of dependencyGenerationProvidersV1(storeRoot,pending.pop()!))if(!closure.has(provider)){closure.add(provider);pending.push(provider);}
 return Object.freeze({...plan,bound:Object.freeze([...closure].sort(compare))});
}

/** 🧾️ Records that a consumer binds the given scopes: the row of a scope is replaced, the rows of other scopes stay, and nothing is written when the rows did not change; `dropped` names the links of the replaced rows that no row binds any more, which the caller must unbind before their generation may be collected. A record that cannot be written throws, because an unrecorded binding would let a collector retire what the consumer runs on. */
export function registerDependencyConsumerV1(storeRoot:string,root:string,rows:readonly DependencyConsumerRowV1[],nowMs:number=Date.now()):Readonly<{id:string;changed:boolean;dropped:readonly string[]}>{
 const id=dependencyConsumerIdV1(root),directory=directoryOf(storeRoot),path=join(directory,id+protocol.suffix);
 let previous:DependencyConsumerV1|undefined;
 try{const value=JSON.parse(readFileSync(path,"utf8")) as DependencyConsumerV1;if(!consumerSchema.validate(value).length&&value.root===root)previous=value;}catch{}
 const merged=new Map<string,DependencyConsumerRowV1>((previous?.rows??[]).map(row=>[row.scope,row])),replaced=new Set(rows.map(row=>row.scope)),before=(previous?.rows??[]).filter(row=>replaced.has(row.scope)).flatMap(row=>row.links);
 for(const row of rows)merged.set(row.scope,Object.freeze({scope:row.scope,generation:row.generation,links:Object.freeze([...row.links].sort(compare))}));
 const kept=new Set([...merged.values()].flatMap(row=>row.links)),dropped=Object.freeze([...new Set(before.filter(link=>!kept.has(link)))].sort(compare));
 const next:DependencyConsumerV1={version:1,purpose:"dependency-consumer",root,atMs:previous!==undefined&&JSON.stringify(previous.rows)===JSON.stringify([...merged.values()].sort((left,right)=>compare(left.scope,right.scope)))?previous.atMs:nowMs,rows:[...merged.values()].sort((left,right)=>compare(left.scope,right.scope))};
 if(previous!==undefined&&JSON.stringify(previous)===JSON.stringify(next))return {id,changed:false,dropped};
 if(consumerSchema.validate(next).length)throw refuseCachingV1("invalid","bootstrap.closed-dependency-consumer-record-required");
 const text=JSON.stringify(next)+"\n";if(Buffer.byteLength(text)>protocol.maximumBytes)throw refuseCachingV1("invalid","bootstrap.bounded-dependency-consumer-record-required");
 mkdirSync(directory,{recursive:true});
 const temporary=join(directory,id+"."+process.pid+"."+randomBytes(6).toString("hex")+".tmp");
 try{writeFileSync(temporary,text,{flag:"wx",mode:0o600});renameSync(temporary,path);}finally{rmSync(temporary,{force:true});}
 return {id,changed:true,dropped};
}

/** 🧹️ Removes the records of consumers whose root is gone; best effort, a record that stays only keeps nothing pinned because its root is still absent. Returns the removed ids. */
export function pruneDeadDependencyConsumersV1(storeRoot:string,dead:readonly string[]):readonly string[]{
 const removed:string[]=[];
 for(const id of dead)if(KEY.test(id))try{unlinkSync(join(directoryOf(storeRoot),id+protocol.suffix));removed.push(id);}catch{}
 return removed.sort(compare);
}


const into=(storeRoot:string,target:string):boolean=>{const generations=resolve(storeRoot,"j"),bases=[generations];try{bases.push(realpathSync(generations));}catch{}return bases.some(base=>within(base,target)!==undefined);};
const storeLinkTarget=(storeRoot:string,path:string):string|undefined=>{try{if(!lstatSync(path).isSymbolicLink())return undefined;const target=resolve(dirname(path),readlinkSync(path));return into(storeRoot,target)?target:undefined;}catch{return undefined;}};
const dangling=(path:string):boolean=>{try{return statSync(path,{throwIfNoEntry:false})===undefined;}catch(error){return absent(error);}};

/** 🔓️ Unbinds the given links of a checkout: removes each one that is a symbolic link into the generations of the store, so a dropped binding never outlives the pin of its generation. Returns the removed links. */
export function unbindDependencyLinksV1(storeRoot:string,workspace:string,links:readonly string[]):readonly string[]{
 const removed:string[]=[];
 for(const link of links){const path=join(workspace,...link.split("/"));if(storeLinkTarget(storeRoot,path)===undefined)continue;try{unlinkSync(path);removed.push(link);}catch{}}
 return Object.freeze(removed.sort(compare));
}

/** 🔭️ Finds every link of a checkout that the dependency layer made, whatever its name (a binding `node_modules`, a hidden `.<digest>` alias that preserved a displaced endpoint): a symbolic link into the generations of the store whose target is gone (a work image retired while a link still named it); it never follows a link and never reads below `node_modules`, `target`, `dist`, `.git` or `.cache`. `checkpoint` runs once per directory so a long walk stays cancellable. */
export function findDanglingDependencyLinksV1(storeRoot:string,workspace:string,checkpoint:()=>void=()=>{}):readonly string[]{
 const root=resolve(workspace),found:string[]=[],pending=[root];
 while(pending.length){
  checkpoint();const directory=pending.pop()!;let entries:import("node:fs").Dirent[];
  try{entries=readdirSync(directory,{withFileTypes:true});}catch{continue;}
  for(const entry of entries){
   const path=join(directory,entry.name);
   if(entry.isSymbolicLink()){if(dangling(path)&&storeLinkTarget(storeRoot,path)!==undefined)found.push(relative(root,path).split(sep).join("/"));continue;}
   if(entry.isDirectory()&&entry.name!=="node_modules"&&!sweep.skipped.includes(entry.name))pending.push(path);
  }
 }
 return Object.freeze(found.sort(compare));
}

/** 🩹️ Repairs the dangling Source links of a checkout without a person: unbinds every dangling link of the recorded rows at once, and sweeps the whole checkout for further ones when no sweep of it is younger than `intervalMs`; the sweep is stamped beside the record of the consumer together with the version of its rules (`rules`), so a change of what counts as a dependency link sweeps again at once. Returns the removed links. */
export function repairDanglingDependencyLinksV1(storeRoot:string,workspace:string,checkpoint:()=>void=()=>{},nowMs:number=Date.now()):readonly string[]{
 const root=resolve(workspace),id=dependencyConsumerIdV1(root),stamp=join(directoryOf(storeRoot),id+sweep.suffix),removed=new Set<string>();
 const recorded=readDependencyConsumersV1(storeRoot).consumers.find(row=>row.id===id)?.value.rows.flatMap(row=>row.links)??[];
 for(const link of unbindDependencyLinksV1(storeRoot,root,recorded.filter(link=>dangling(join(root,...link.split("/"))))))removed.add(link);
 let sweptAtMs=0;try{const swept=JSON.parse(readFileSync(stamp,"utf8")) as {atMs:number;rules?:number};if(swept.rules===sweep.rules)sweptAtMs=swept.atMs;}catch{}
 if(nowMs-sweptAtMs>=sweep.intervalMs||nowMs<sweptAtMs){
  for(const link of unbindDependencyLinksV1(storeRoot,root,findDanglingDependencyLinksV1(storeRoot,root,checkpoint)))removed.add(link);
  try{mkdirSync(directoryOf(storeRoot),{recursive:true});const temporary=stamp+"."+process.pid+"."+randomBytes(6).toString("hex")+".tmp";try{writeFileSync(temporary,JSON.stringify({version:1,rules:sweep.rules,atMs:nowMs})+"\n",{flag:"wx",mode:0o600});renameSync(temporary,stamp);}finally{rmSync(temporary,{force:true});}}catch{}
 }
 return Object.freeze([...removed].sort(compare));
}
