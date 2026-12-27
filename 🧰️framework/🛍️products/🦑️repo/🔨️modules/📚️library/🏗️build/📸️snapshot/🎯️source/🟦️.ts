import {createHash} from "node:crypto";
import {copyFileSync,lstatSync,mkdirSync,readFileSync,readdirSync,renameSync,rmSync} from "node:fs";
import {dirname,isAbsolute,join,posix} from "node:path";
import projectSchema from "../../🧬️schema/📋️project/🔣️.json" with {type:"json"};
import {generatedCargoComponentTargetV1,generatedCargoComponentModelTargetV1,generatedCargoComponentDescribeTargetV1,hasGeneratedCargoComponentLibraryV1,hasGeneratedCargoComponentV1,matchGeneratedTargetV1} from "./🧬️generated/🟨️.mjs";
import {runtimeParseTomlV1} from "../../../../../../../🔨️modules/⚙️runtime/📄️parse/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {snapshotTextV1,type SnapshotTextKeyV1} from "../📖️texts/🟦️.ts";
import type {SnapshotPolicyV1} from "../🪨️lane-store/🟦️.ts";

/** 🎯️ Where one task reads and runs: `snapshot` executes graph and task on the immutable source snapshot, `live` reads the working tree as it changes.
 * @see ../../🧬️schema/📋️project/🔣️.json */
export type SnapshotSourceKindV1="snapshot"|"live";

/** 🗺️ The resolved execution source of one `run`: the kind, whether `--source` or the manifest chose it, the task, the extra top-level roots the snapshot must hold and the declared outputs (checkout-relative, `/`) that are published back on success. */
export type SnapshotSourcePlanV1=Readonly<{kind:SnapshotSourceKindV1;from:"option"|"declared";task:string;roots:readonly string[];outputs:readonly string[]}>;

const registryFileV1="📋️build-owners.json",patternV1=/[*?[\]{}!]/u;
const readTextV1=(path:string):string|undefined=>{try{return readFileSync(path,"utf8");}catch{return undefined;}};
const hashV1=(path:string):string=>createHash("sha256").update(readFileSync(path)).digest("hex");
const bytesV1=(left:string,right:string):number=>Buffer.compare(Buffer.from(left),Buffer.from(right));
const placeV1=(root:string,path:string):string=>join(root,...path.split("/"));

/** 🚫️ A refusal the front door states and answers with exit code 2 instead of starting the command. */
export class SnapshotRefusalV1 extends Error{}

/** 🗣️ A refusal stated in the chosen language, or in both when none is chosen (no default language). */
export function snapshotSourceRefusalV1(environment:NodeJS.ProcessEnv,key:SnapshotTextKeyV1,values:Readonly<Record<string,string>>={}):SnapshotRefusalV1{
 const languages=environment.SEMIO_LANGUAGE==="de"?["de"] as const:environment.SEMIO_LANGUAGE==="en"?["en"] as const:["en","de"] as const;
 return new SnapshotRefusalV1(languages.map(language=>snapshotTextV1(language,key,values)).join("\n"));
}

/** 📌️ A pin of `--snapshot` or `SEMIO_SOURCE_SNAPSHOT_REUSE`: `last` or one full digest. */
export const snapshotPinV1=(value:string):boolean=>/^(last|sha256:[a-f0-9]{64})$/u.test(value);

/** ✂️ Takes `--source=<snapshot|live>` and `--snapshot=<last|digest>` (or the same with a space) out of the arguments before the `--` tail: the remaining arguments never contain them, so no later reader needs to know them. A value outside the allowed ones, or two disagreeing values of one option, is refused in both languages. */
export function takeSnapshotSourceOptionV1(argv:readonly string[],environment:NodeJS.ProcessEnv={}):Readonly<{argv:readonly string[];choice?:SnapshotSourceKindV1;pin?:string}>{
 const boundary=argv.indexOf("--"),head=boundary<0?argv:argv.slice(0,boundary),tail=boundary<0?[]:argv.slice(boundary),kept:string[]=[],values:Record<"source"|"snapshot",string[]>={source:[],snapshot:[]};
 for(let index=0;index<head.length;index++){
  const word=head[index]!,name=/^--(source|snapshot)(=|$)/u.exec(word);
  if(name===null)kept.push(word);
  else values[name[1] as "source"|"snapshot"].push(name[2]==="="?word.slice(name[0].length):head[++index]??"");
 }
 const [choice]=values.source,[pin]=values.snapshot;
 if(choice!==undefined&&(choice!=="snapshot"&&choice!=="live"||values.source.some(value=>value!==choice)))throw snapshotSourceRefusalV1(environment,"source.invalid",{value:values.source.join(",")});
 if(pin!==undefined&&(!snapshotPinV1(pin)||values.snapshot.some(value=>value!==pin)))throw snapshotSourceRefusalV1(environment,"pin.invalid",{value:values.snapshot.join(",")});
 if(choice===undefined&&pin===undefined)return {argv};
 return {argv:[...kept,...tail],...choice===undefined?{}:{choice:choice as SnapshotSourceKindV1},...pin===undefined?{}:{pin}};
}

type OwnerV1=Readonly<{name:string;root:string;manifest:string}>;
type TargetV1=Readonly<{outputs?:readonly string[];metadata?:Readonly<{semio?:Readonly<{executionSource?:unknown}>}>}>;

/** 🧩️ The target a project-graph generator derives for an owner, resolved by name from the schema-first family table that the generator itself reads (the snapshot child resolves the catalog inside its own source, so the name and its outputs are all the front door needs): the row of the matching family, nothing when the owner generates no such target.
 * @see ./🧬️generated/🔣️.json */
export const snapshotGeneratedTargetV1=(owner:string,target:string):TargetV1|undefined=>{const match=matchGeneratedTargetV1(owner,target);return match===undefined?undefined:{outputs:match.outputs};};

function snapshotCargoComponentV1(owner:OwnerV1,target:string,root:string,read:(path:string)=>string|undefined):TargetV1|undefined{
 const selected=[generatedCargoComponentTargetV1,generatedCargoComponentModelTargetV1,generatedCargoComponentDescribeTargetV1].find(row=>row.name===target);
 if(selected===undefined||posix.basename(owner.manifest)!=="Cargo.toml")return undefined;
 const text=read(placeV1(root,owner.manifest));
 if(text===undefined)return undefined;
 try{
  const manifest=runtimeParseTomlV1(text) as {package?:{name?:unknown}};
  if(manifest.package?.name!==owner.name||!hasGeneratedCargoComponentV1(manifest)||!hasGeneratedCargoComponentLibraryV1(manifest))return undefined;
   return selected.name===generatedCargoComponentDescribeTargetV1.name?{outputs:[],metadata:{semio:{executionSource:{kind:"live"}}}}:{outputs:[(selected as {output:string}).output]};
 }catch{return undefined;}
}

const outputPathV1=(owner:OwnerV1,value:string,task:string,environment:NodeJS.ProcessEnv):string=>{
 const project=value.startsWith("{projectRoot}/")?posix.join(owner.root,value.slice(14)):value.startsWith("{workspaceRoot}/")?posix.normalize(value.slice(16)):value;
 const path=posix.normalize(project).replace(/\/+$/u,"");
 if(patternV1.test(path)||path===""||path==="."||path.startsWith("../")||path===".."||isAbsolute(path)||/^[A-Za-z]:/u.test(path))throw snapshotSourceRefusalV1(environment,"source.pattern",{output:value,task});
 return path;
};

/** 🧭️ Resolves the execution source of a `run` operation: `--source` wins, otherwise the task's `metadata.semio.executionSource` in its project manifest (found through the owner registry, validated against the project schema); nothing when neither names one. A task that runs on the snapshot must declare literal outputs, a pattern or an unknown task is refused before anything starts.
 * @see ../../🧬️schema/📋️project/🔣️.json */
export function snapshotSourcePlanV1(request:Readonly<{root:string;operation:readonly string[];choice?:SnapshotSourceKindV1;environment?:NodeJS.ProcessEnv}>,read:(path:string)=>string|undefined=readTextV1):SnapshotSourcePlanV1|undefined{
 const task=request.operation[1],environment=request.environment??{};
 if(request.operation[0]!=="run"||task===undefined||task.startsWith("-"))return undefined;
 const [project,target]=task.split(":"),registry=read(join(request.root,registryFileV1));
 const owner=registry===undefined||target===undefined?undefined:(JSON.parse(registry).owners as readonly OwnerV1[]).find(row=>row.name===project);
 const manifest=owner===undefined||!owner.manifest.endsWith("project.json")?undefined:read(placeV1(request.root,owner.manifest));
 const row=owner===undefined||target===undefined?undefined:(manifest===undefined?undefined:(JSON.parse(manifest).targets as Readonly<Record<string,TargetV1>>|undefined)?.[target])??snapshotGeneratedTargetV1(owner.name,target)??snapshotCargoComponentV1(owner,target,request.root,read);
 if(owner===undefined||row===undefined){
  if(request.choice!==undefined)throw snapshotSourceRefusalV1(environment,"source.unknown",{task});
  return undefined;
 }
 const declared=row.metadata?.semio?.executionSource as {kind:SnapshotSourceKindV1;roots?:readonly string[]}|undefined;
 if(declared!==undefined){
  const errors=validateJsonSchemaSubset({$defs:projectSchema.$defs,$ref:"#/$defs/ExecutionSource"} as never,declared);
  if(errors.length)throw snapshotSourceRefusalV1(environment,"source.declaration",{task,reason:errors.map(error=>String(typeof error==="string"?error:(error as {message?:string}).message??JSON.stringify(error))).join("; ")});
 }
 const kind=request.choice??declared?.kind;
 if(kind===undefined)return undefined;
 const from=request.choice!==undefined?"option" as const:"declared" as const;
 if(kind==="live")return {kind,from,task,roots:[],outputs:[]};
 return {kind,from,task,roots:[...new Set(declared?.roots??[])].sort(bytesV1),outputs:[...new Set((row.outputs??[]).map(output=>outputPathV1(owner,output,task,environment)))].sort(bytesV1)};
}

/** 🛤️ The lane of a snapshot that holds extra roots: one per distinct root set, so its closure never mixes with the default lanes; the default lane when no extra root is named. */
export const snapshotSourceLaneV1=(roots:readonly string[]):string|undefined=>roots.length?"source-"+createHash("sha256").update(JSON.stringify([...roots])).digest("hex").slice(0,8):undefined;

/** 🧱️ The snapshot policy with the declared extra roots added to its own. */
export const snapshotSourceLimitsV1=(limits:SnapshotPolicyV1,roots:readonly string[]):SnapshotPolicyV1=>roots.length?{...limits,roots:[...new Set([...limits.roots,...roots])]} as SnapshotPolicyV1:limits;

/** 📤️ What publishing wrote: the files copied to the live tree with their new hash, and the stale live files removed. */
export type SnapshotPublicationV1=Readonly<{published:ReadonlyMap<string,string>;removed:readonly string[]}>;

const filesV1=(root:string,path:string,found:string[]):void=>{
 let info;try{info=lstatSync(placeV1(root,path));}catch{return;}
 if(info.isSymbolicLink())return;
 if(info.isFile()){found.push(path);return;}
 if(info.isDirectory())for(const entry of readdirSync(placeV1(root,path)))filesV1(root,path+"/"+entry,found);
};

/** 📤️ Publishes declared outputs from the snapshot to the live tree: every regular file below an output (a file or a folder) is copied atomically (a hidden file beside it, then a rename); for a folder, live files the snapshot no longer holds are removed, so the live output equals the snapshot output. An output the snapshot does not hold is left alone; links are never followed. Returns the hash of every written file so the verdict never counts the write as an outside edit. */
export function snapshotPublishOutputsV1(request:Readonly<{liveRoot:string;snapshotRoot:string;outputs:readonly string[]}>):SnapshotPublicationV1{
 const published=new Map<string,string>(),removed:string[]=[];
 for(const output of request.outputs){
  const inside:string[]=[];filesV1(request.snapshotRoot,output,inside);
  if(!inside.length)continue;
  for(const path of inside.sort(bytesV1)){
   const from=placeV1(request.snapshotRoot,path),to=placeV1(request.liveRoot,path),temporary=`${to}.publish-${process.pid}`;
   mkdirSync(dirname(to),{recursive:true});copyFileSync(from,temporary);renameSync(temporary,to);published.set(path,hashV1(to));
  }
  const outside:string[]=[];filesV1(request.liveRoot,output,outside);
  if(outside.length!==1||outside[0]!==output)for(const path of outside.sort(bytesV1))if(!published.has(path)){rmSync(placeV1(request.liveRoot,path),{force:true});removed.push(path);}
 }
 return {published,removed};
}
