import {lstatSync,readFileSync,readdirSync,rmdirSync} from "node:fs";
import {join} from "node:path";
import {retireArtifactDirectoriesV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/📤️publication/🟦️.ts";
import {formatCacheBytesV1,type CacheLanguageV1} from "../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import {bytesBelow} from "../🪦️source-cut-products/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const declared=schema.properties.policy.properties,policy={directory:declared.directory.const,pinDirectories:declared.pinDirectories.const as readonly string[],marker:declared.marker.const,keyPattern:new RegExp(declared.keyPattern.const,"u"),modes:declared.modes.const as readonly string[],minimumAgeMilliseconds:declared.minimumAgeMilliseconds.const,keepNewest:declared.keepNewest.const,maximumRetiredPerRun:declared.maximumRetiredPerRun.const,messages:declared.messages.properties},maximumMarkerBytes=1048576;
export type PublishedOutputFactV1=Readonly<{key:string;mode:string;owner:string|null;published:boolean;ageMs:number}>;
export type PublishedOutputReasonV1="foreign"|"unowned"|"newest"|"young"|"deferred";
export type PublishedOutputsVerdictV1=Readonly<{retire:readonly string[];keep:Readonly<Record<string,PublishedOutputReasonV1>>}>;
const identity=(row:Readonly<{key:string;mode:string}>):string=>row.key+"/"+row.mode;

/** 📤️ Decides which publications (`<key>/<mode>`, a build output and the pinned copies of it) are superseded: a name that is no key or mode stays, a publication whose marker names no owner stays, the declared number of newest builds of one owner and mode stays (ranked by last write, then by key), a build written within the declared age stays, a pinned copy without its publication is retired once old, and at most the declared number is retired per run (names in order, the rest is deferred). Pure.
 * @see ./🧬️schema/🔣️.json */
export function retiredPublishedOutputsV1(facts:Readonly<{present:readonly PublishedOutputFactV1[]}>):PublishedOutputsVerdictV1{
 const valid=(row:PublishedOutputFactV1):boolean=>policy.keyPattern.test(row.key)&&policy.modes.includes(row.mode),groups=new Map<string,PublishedOutputFactV1[]>(),rank=new Map<string,number>(),keep:Record<string,PublishedOutputReasonV1>={},retire:string[]=[];
 for(const row of facts.present)if(valid(row)&&row.published&&row.owner!==null){const group=row.owner+"\u0000"+row.mode;groups.set(group,[...groups.get(group)??[],row]);}
 for(const members of groups.values())[...members].sort((left,right)=>left.ageMs-right.ageMs||(identity(left)<identity(right)?-1:1)).forEach((row,position)=>rank.set(identity(row),position));
 for(const row of[...facts.present].sort((left,right)=>identity(left)<identity(right)?-1:identity(left)>identity(right)?1:0)){
  const name=identity(row);
  if(!valid(row))keep[name]="foreign";
  else if(row.published&&row.owner===null)keep[name]="unowned";
  else if(row.published&&rank.get(name)!<policy.keepNewest)keep[name]="newest";
  else if(row.ageMs<policy.minimumAgeMilliseconds)keep[name]="young";
  else if(retire.length>=policy.maximumRetiredPerRun)keep[name]="deferred";
  else retire.push(name);
 }
 return Object.freeze({retire:Object.freeze(retire),keep:Object.freeze(keep)});
}

const modified=(path:string):number=>{try{return lstatSync(path).mtimeMs;}catch{return 0;}};
const directoryNames=(path:string):string[]=>{try{return readdirSync(path).filter(name=>{const facts=lstatSync(join(path,name));return facts.isDirectory()&&!facts.isSymbolicLink();});}catch{return [];}};
const ownerOf=(directory:string):string|null=>{
 try{
  const path=join(directory,policy.marker),facts=lstatSync(path);
  if(!facts.isFile()||facts.size>maximumMarkerBytes)return null;
  const marker=JSON.parse(readFileSync(path,"utf8")) as {version?:unknown;owner?:unknown}|null;
  return marker?.version===1&&typeof marker.owner==="string"&&marker.owner!==""?marker.owner:null;
 }catch{return null;}
};

/** 🔭️ The facts of one publication below the compiler store `store`: whether its output directory exists, the owner its marker names and the time since anything wrote to the output, its pinned copies or their directories. */
export function publishedOutputFactV1(store:string,key:string,mode:string,nowMs:number):PublishedOutputFactV1{
 const directory=join(store,policy.directory,key,mode),present=directoryNames(join(store,policy.directory,key)).includes(mode),pins=policy.pinDirectories.map(base=>join(store,base,key,mode));
 const newest=Math.max(modified(directory),modified(join(directory,policy.marker)),...pins.flatMap(pin=>[modified(pin),...directoryNames(pin).map(name=>modified(join(pin,name)))]));
 return Object.freeze({key,mode,owner:present?ownerOf(directory):null,published:present,ageMs:Math.max(0,nowMs-newest)});
}

const text=(language:CacheLanguageV1,id:keyof typeof policy.messages,values:Readonly<Record<string,string|number>>={}):string=>
 Object.entries(values).reduce((line,[key,value])=>line.replaceAll("{"+key+"}",String(value)),policy.messages[id].properties[language].const);
const prune=(path:string):void=>{try{rmdirSync(path);}catch{}};

/** 🧹️ Retires the superseded build outputs below the compiler store `store` (`published/<key>/<mode>` and the pinned copies below `pinned/<key>/<mode>` and `pinned-pair/<key>/<mode>`): reads the facts, keeps what {@link retiredPublishedOutputsV1} keeps and removes the rest, pinned copies first (a dry run only counts). A pinned copy or an output that a build or a running consumer holds (the exclusive try-lease of `artifact:<directory>` in `leaseDirectory` is refused) keeps its publication whole, and one written since the facts were read stays, so a build that starts or publishes meanwhile is never touched. Cancellable between publications; the next consumer republishes what was retired.
 * @see ./🧬️schema/🔣️.json */
export async function retirePublishedOutputsV1(store:string,leaseDirectory:string,dryRun:boolean,language:CacheLanguageV1,signal:AbortSignal,nowMs:number=Date.now()):Promise<string>{
 const found=new Map<string,Readonly<{key:string;mode:string}>>();
 for(const base of[policy.directory,...policy.pinDirectories])for(const key of directoryNames(join(store,base)))for(const mode of directoryNames(join(store,base,key)))found.set(key+"/"+mode,{key,mode});
 const facts=[...found.values()].map(row=>publishedOutputFactV1(store,row.key,row.mode,nowMs)),verdict=retiredPublishedOutputsV1({present:facts});
 if(!verdict.retire.length)return text(language,"none");
 const sizeOf=(id:string):number=>[policy.directory,...policy.pinDirectories].reduce((sum,base)=>sum+bytesBelow(join(store,base,id),{left:1_000_000}),0);
 if(dryRun)return text(language,"wouldRetire",{count:verdict.retire.length,bytes:formatCacheBytesV1(verdict.retire.reduce((sum,id)=>sum+sizeOf(id),0))});
 let freed=0,done=0,held=0;
 for(const id of verdict.retire){
  signal.throwIfAborted();
  const before=facts.find(row=>identity(row)===id)!,now=publishedOutputFactV1(store,before.key,before.mode,nowMs);
  if(now.ageMs!==before.ageMs||now.owner!==before.owner||now.published!==before.published)continue;
  const published=join(store,policy.directory,id),pinned=policy.pinDirectories.map(base=>join(store,base,id)),bytes=sizeOf(id),options={leaseDirectory,signal};
  const pins=await retireArtifactDirectoriesV1(pinned.flatMap(pin=>directoryNames(pin).map(name=>join(pin,name))),options);
  if(pins.held.length){held++;continue;}
  const output=await retireArtifactDirectoriesV1([published],options);
  if(output.held.length){held++;continue;}
  for(const base of policy.pinDirectories){prune(join(store,base,id));prune(join(store,base,before.key));}prune(join(store,policy.directory,before.key));
  freed+=bytes;done++;
 }
 return done===0&&held===0?text(language,"none"):text(language,"retired",{count:done,bytes:formatCacheBytesV1(freed),held});
}
