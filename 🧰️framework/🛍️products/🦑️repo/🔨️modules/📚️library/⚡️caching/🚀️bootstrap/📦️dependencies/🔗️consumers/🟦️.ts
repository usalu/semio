import {createHash,randomBytes} from "node:crypto";
import {lstatSync,mkdirSync,readFileSync,readdirSync,readlinkSync,realpathSync,renameSync,rmSync,unlinkSync,writeFileSync} from "node:fs";
import {dirname,isAbsolute,join,relative,resolve,sep} from "node:path";
import {compileJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🔗️ The closed rules of the consumer registry: which directory of the store holds it, how a consumer is named and the bounds of one record.
 * @see ./🧬️schema/🔣️.json */
export const dependencyConsumerProtocolV1=schema.$defs.Protocol.const;
const protocol=dependencyConsumerProtocolV1,KEY=new RegExp(schema.$defs.Key.pattern,"u"),consumerSchema=compileJsonSchemaSubset(schema.$defs.Consumer as never,schema as never);

export type DependencyConsumerRowV1=Readonly<{scope:string;generation:string;links:readonly string[]}>;
export type DependencyConsumerV1=Readonly<{version:1;purpose:"dependency-consumer";root:string;atMs:number;rows:readonly DependencyConsumerRowV1[]}>;
export type DependencyConsumerObservationV1=Readonly<{id:string;root:"present"|"absent"|"unknown";rows:readonly Readonly<{scope:string;generation:string;targets:readonly (string|null)[]}>[]}>;
export type DependencyConsumerPinsV1=Readonly<{bound:readonly string[];dead:readonly string[];consumers:readonly Readonly<{id:string;keys:readonly string[]}>[]}>;
export type DependencyBindingV1=Readonly<{sourceDirectory:string;targetDirectory:string}>;

const compare=(left:string,right:string):number=>left<right?-1:left>right?1:0;

/** 🏷️ Names one consumer, a checkout or snapshot lane root, by the first digits of the digest of its absolute path. */
export function dependencyConsumerIdV1(root:string):string{
 if(typeof root!=="string"||!isAbsolute(root)||root.length>256||root.includes("\0"))throw Error("Bounded absolute consumer root required");
 return createHash("sha256").update(root).digest("hex").slice(0,protocol.idUnits);
}

/** 🧭️ Names the virtual root every ready receipt of a store binds its Source links to: a generation describes what it provides, never the checkout that links it, so any root of the store may share it. The directory is never created. */
export function dependencyConsumerNeutralRootV1(storeRoot:string):string{return join(resolve(storeRoot),protocol.directory,protocol.neutralRoot);}

const within=(root:string,path:string):string|undefined=>{const child=relative(root,path);return child!==".."&&!child.startsWith(".."+sep)&&!isAbsolute(child)?child:undefined;};

/** 🪞️ Rebases the Source links of one binding set from a real checkout onto the neutral root of the store, so the receipt that carries them is identical for every consumer. */
export function neutralizeDependencyBindingsV1<T extends DependencyBindingV1>(bindings:readonly T[],workspace:string,storeRoot:string):readonly T[]{
 const neutral=dependencyConsumerNeutralRootV1(storeRoot);
 return Object.freeze(bindings.map(row=>{const child=within(resolve(workspace),row.sourceDirectory);if(child===undefined||child==="")throw Error("Source binding inside its checkout required");return Object.freeze({...row,sourceDirectory:join(neutral,child)});}));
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
 let workspace=dirname(first.sourceDirectory);for(const part of scope==="."?[]:scope.split("/")){if(part==="")throw Error("Canonical scope required");workspace=dirname(workspace);}
 return Object.freeze({workspace,storeRoot:dirname(dirname(dirname(first.targetDirectory)))});
}

/** 🧮️ Decides what every consumer pins and which consumers are dead: a consumer whose root is gone pins nothing, every other one pins the generation each of its rows names and every generation that one of its links resolves into. Pure; the Python oracle of the tests agrees.
 * @see ./🧪️tests/🐍️.py */
export function planDependencyConsumerPinsV1(observations:readonly DependencyConsumerObservationV1[]):DependencyConsumerPinsV1{
 const bound=new Set<string>(),dead:string[]=[],consumers:{id:string;keys:readonly string[]}[]=[];
 for(const row of observations){
  if(row.root==="absent"){dead.push(row.id);continue;}
  const keys=new Set<string>();
  for(const item of row.rows){keys.add(item.generation.slice(0,protocol.idUnits));for(const target of item.targets)if(target!==null)keys.add(target);}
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

/** 📌️ Reads what every consumer of the store pins; `undefined` when a record cannot be read, because then nothing is known to be unused. */
export function readDependencyConsumerPinsV1(storeRoot:string):DependencyConsumerPinsV1|undefined{
 const registry=readDependencyConsumersV1(storeRoot);
 if(registry.status==="unreadable")return undefined;
 return planDependencyConsumerPinsV1(registry.consumers.map(row=>observeDependencyConsumerV1(storeRoot,row.id,row.value)));
}

/** 🧾️ Records that a consumer binds the given scopes: the row of a scope is replaced, the rows of other scopes stay, and nothing is written when the rows did not change. A record that cannot be written throws, because an unrecorded binding would let a collector retire what the consumer runs on. */
export function registerDependencyConsumerV1(storeRoot:string,root:string,rows:readonly DependencyConsumerRowV1[],nowMs:number=Date.now()):Readonly<{id:string;changed:boolean}>{
 const id=dependencyConsumerIdV1(root),directory=directoryOf(storeRoot),path=join(directory,id+protocol.suffix);
 let previous:DependencyConsumerV1|undefined;
 try{const value=JSON.parse(readFileSync(path,"utf8")) as DependencyConsumerV1;if(!consumerSchema.validate(value).length&&value.root===root)previous=value;}catch{}
 const merged=new Map<string,DependencyConsumerRowV1>((previous?.rows??[]).map(row=>[row.scope,row]));
 for(const row of rows)merged.set(row.scope,Object.freeze({scope:row.scope,generation:row.generation,links:Object.freeze([...row.links].sort(compare))}));
 const next:DependencyConsumerV1={version:1,purpose:"dependency-consumer",root,atMs:previous!==undefined&&JSON.stringify(previous.rows)===JSON.stringify([...merged.values()].sort((left,right)=>compare(left.scope,right.scope)))?previous.atMs:nowMs,rows:[...merged.values()].sort((left,right)=>compare(left.scope,right.scope))};
 if(previous!==undefined&&JSON.stringify(previous)===JSON.stringify(next))return {id,changed:false};
 if(consumerSchema.validate(next).length)throw Error("Closed dependency consumer record required");
 const text=JSON.stringify(next)+"\n";if(Buffer.byteLength(text)>protocol.maximumBytes)throw Error("Bounded dependency consumer record required");
 mkdirSync(directory,{recursive:true});
 const temporary=join(directory,id+"."+process.pid+"."+randomBytes(6).toString("hex")+".tmp");
 try{writeFileSync(temporary,text,{flag:"wx",mode:0o600});renameSync(temporary,path);}finally{rmSync(temporary,{force:true});}
 return {id,changed:true};
}

/** 🧹️ Removes the records of consumers whose root is gone; best effort, a record that stays only keeps nothing pinned because its root is still absent. Returns the removed ids. */
export function pruneDeadDependencyConsumersV1(storeRoot:string,dead:readonly string[]):readonly string[]{
 const removed:string[]=[];
 for(const id of dead)if(KEY.test(id))try{unlinkSync(join(directoryOf(storeRoot),id+protocol.suffix));removed.push(id);}catch{}
 return removed.sort(compare);
}
