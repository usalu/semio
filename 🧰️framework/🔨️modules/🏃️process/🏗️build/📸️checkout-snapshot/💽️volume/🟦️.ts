import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {existsSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,statSync,writeFileSync} from "node:fs";
import {homedir,tmpdir} from "node:os";
import {detachDiskImageV1} from "../../../💿️image-detach/🟦️.ts";
import {dirname,isAbsolute,join,relative,sep} from "node:path";
import {nativeImageAttachCommandV1} from "../../../📦️artifacts/🏗️native-build/💾️storage/🍎️image/👤️owners/🟦️.ts";
import {probeStorageKitSyncV1,refuseStorageKitWedgedV1} from "../../../📦️artifacts/🏗️native-build/💾️storage/🍎️image/🩺️storagekit/🟦️.ts";
import policy from "./🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

/** 💽️ The closed policy of the overlay volume: where it is mounted, how big it may grow and which marker files it carries.
 * @see ./🧬️schema/🔣️.json */
export type LandOverlayVolumePolicyV1=Readonly<typeof policy>;
/** 💽️ What is observed of the volume: its image file exists, it is mounted, every marker file is in place. */
export type LandOverlayVolumeStateV1=Readonly<{image:boolean;mounted:boolean;marked:boolean}>;
/** 💽️ The next step towards a ready volume: `none` (this platform has no volume), `create`, `attach`, `mark` (write the markers, then mount again so the event daemon sees them) or `ready`. */
export type LandOverlayVolumeStepV1="none"|"create"|"attach"|"mark"|"ready";
/** 🔌️ The ports of mounting: running a command, reading the device of a path, sleeping, whether a process lives and the clock. */
export type LandOverlayVolumePortsV1=Readonly<{run?:(command:string,args:readonly string[],milliseconds?:number)=>Readonly<{status:number|null;output:string}>;deviceOf?:(path:string)=>number|undefined;sleep?:(milliseconds:number)=>void;alive?:(pid:number)=>boolean;now?:()=>number;pid?:number;platform?:string;environment?:NodeJS.ProcessEnv;notice?:(text:string)=>void}>;

const standing=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch(error){return (error as NodeJS.ErrnoException).code==="EPERM";}};
const deviceOf=(path:string):number|undefined=>{try{return statSync(path).dev;}catch{return undefined;}};
const pause=(milliseconds:number):void=>{Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,milliseconds);};
const execute=(command:string,args:readonly string[],milliseconds?:number)=>{const run=spawnSync(command,[...args],{encoding:"utf8",windowsHide:true,killSignal:"SIGKILL",...milliseconds===undefined?{}:{timeout:milliseconds}});return {status:run.status,output:(run.stdout??"")+(run.stderr??"")};};

/** 🛡️ Reads the volume policy under its closed schema.
 * @see ./🧬️schema/🔣️.json */
export function readLandOverlayVolumePolicyV1(value:unknown=policy,definitions:unknown=schema):LandOverlayVolumePolicyV1{
 const errors=validateJsonSchemaSubset({$ref:"#/definitions/Policy"},value,definitions as never);
 if(errors.length)throw Error("land-overlay-volume-invalid:"+JSON.stringify(errors[0]));
 return value as LandOverlayVolumePolicyV1;
}

const rules=readLandOverlayVolumePolicyV1();

/** 🧭️ The next step of the platform for an observed state: no volume off macOS, else create the image, attach it, write the markers, then it is ready. Pure. */
export function landOverlayVolumeNextV1(platform:string,state:LandOverlayVolumeStateV1,limits:LandOverlayVolumePolicyV1=rules):LandOverlayVolumeStepV1{
 if(!(limits.platforms as readonly string[]).includes(platform))return "none";
 if(!state.image)return "create";
 if(!state.mounted)return "attach";
 return state.marked?"ready":"mark";
}

/** 📍️ The mount point, the image file and the lock folder of the volume below a home folder. */
export const landOverlayVolumePathsV1=(home:string=homedir(),limits:LandOverlayVolumePolicyV1=rules):Readonly<{mount:string;image:string;lock:string}>=>Object.freeze({mount:join(home,limits.directory),image:join(home,limits.image),lock:join(home,limits.lock)});

/** 🏷️ Whether every marker file of the policy exists below a volume root with its content. */
export const landOverlayVolumeMarkedV1=(mount:string,limits:LandOverlayVolumePolicyV1=rules):boolean=>limits.markers.every(marker=>{try{return readFileSync(join(mount,marker.path),"utf8")===marker.text;}catch{return false;}});

/** ✍️ Writes the marker files below a volume root: `.fseventsd/no_log` keeps the event daemon from journaling the volume, `.metadata_never_index` keeps Spotlight from indexing it, the identity file names it. Every marker is written on its own and a refusal (on a mounted volume macOS owns `.fseventsd` as root, so `EACCES`) never throws: it answers the markers it could not write, so a volume that only lacks the event-log marker stays usable.
 * @see https://developer.apple.com/library/archive/documentation/Darwin/Conceptual/FSEvents_ProgGuide/FileSystemEventSecurity/FileSystemEventSecurity.html */
export function landOverlayVolumeMarkV1(mount:string,limits:LandOverlayVolumePolicyV1=rules):readonly string[]{
 const failed:string[]=[];
 for(const marker of limits.markers){const path=join(mount,marker.path),parent=dirname(path);try{let valid=false;try{const file=lstatSync(path);valid=lstatSync(parent).isDirectory()&&file.isFile()&&file.nlink===1&&readFileSync(path,"utf8")===marker.text;}catch{}if(valid)continue;mkdirSync(parent,{recursive:true});writeFileSync(path,marker.text);}catch{failed.push(marker.path);}}
 return Object.freeze(failed);
}

/** 🔭️ Observes the volume below a home folder; a mount is a folder on another device than the home folder. */
export function landOverlayVolumeObserveV1(home:string=homedir(),ports:LandOverlayVolumePortsV1={},limits:LandOverlayVolumePolicyV1=rules):LandOverlayVolumeStateV1{
 const paths=landOverlayVolumePathsV1(home,limits),device=ports.deviceOf??deviceOf,mounted=device(paths.mount)!==undefined&&device(paths.mount)!==device(home);
 return Object.freeze({image:existsSync(paths.image),mounted,marked:mounted&&landOverlayVolumeMarkedV1(paths.mount,limits)});
}

const fill=(argument:string,values:Readonly<Record<string,string>>):string=>argument.replace(/<(\w+)>/gu,(_,key:string)=>values[key]??"");
const text=(entry:Readonly<{en:string;de:string}>,values:Readonly<Record<string,string>>):string=>(entry.en+" | "+entry.de).replace(/\{(\w+)\}/gu,(_,key:string)=>values[key]??"");

function lockV1(path:string,ports:LandOverlayVolumePortsV1,limits:LandOverlayVolumePolicyV1):()=>void{
 const isAlive=ports.alive??standing,now=ports.now??Date.now,sleep=ports.sleep??pause,self=ports.pid??process.pid,started=now();
 for(;;){
  try{mkdirSync(path);writeFileSync(join(path,"pid"),String(self));return ()=>rmSync(path,{recursive:true,force:true});}
  catch(error){if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error;}
  let pid=0;try{pid=Number(readFileSync(join(path,"pid"),"utf8"));}catch{}
  const fresh=pid===0&&now()-(()=>{try{return statSync(path).mtimeMs;}catch{return 0;}})()<limits.wait.freshLockMilliseconds;
  if(!fresh&&!(pid>0&&pid!==self&&isAlive(pid))){rmSync(path,{recursive:true,force:true});continue;}
  if(now()-started>limits.wait.lockMilliseconds)throw Error("overlay volume lock busy");
  sleep(limits.wait.pollMilliseconds);
 }
}

const memo=new Map<string,string|undefined>();

/** 💽️ Makes the overlay volume ready below a home folder and returns its mount point: on macOS one sparse APFS image (`diskutil image`) is created once, attached invisible to the Finder (`--nobrowse`) at a short mount point and carries `.fseventsd/no_log` and `.metadata_never_index`, so whole-tree overlay clones and removals neither grow the event daemon's journal nor feed Spotlight; the markers are written before the volume is mounted the last time so the daemon honours them. Racing processes serialize on a lock folder, a ready volume costs two `stat` calls. Linux and Windows have no such volume and answer `undefined`, as does a switched-off or failed volume (one bilingual notice, overlays stay on the boot volume). Never throws, never needs privileges.
 * @see ./🧬️schema/🔣️.json
 * @see https://ss64.com/mac/diskutil.html */
export function landEnsureOverlayVolumeV1(home:string=homedir(),ports:LandOverlayVolumePortsV1={},limits:LandOverlayVolumePolicyV1=rules):string|undefined{
 const platform=ports.platform??process.platform,environment=ports.environment??process.env,paths=landOverlayVolumePathsV1(home,limits);
 if(environment[limits.variable]===limits.off||!(limits.platforms as readonly string[]).includes(platform))return undefined;
 const key=home+"\n"+platform;
 if(ports.run===undefined&&ports.deviceOf===undefined){const known=memo.get(key);if(known!==undefined)return known;}
 const done=(value:string|undefined):string|undefined=>{if(ports.run===undefined&&ports.deviceOf===undefined&&value!==undefined)memo.set(key,value);return value;};
 if(landOverlayVolumeNextV1(platform,landOverlayVolumeObserveV1(home,ports,limits),limits)==="ready")return done(paths.mount);
 const run=ports.run??execute;
 const attach=():Readonly<{status:number|null;output:string}>=>{
  if(probeStorageKitSyncV1((program,args,milliseconds)=>({timedOut:run(program,args,milliseconds).status===null}),ports.now??Date.now)==="wedged")throw refuseStorageKitWedgedV1(paths.image);
  const command=nativeImageAttachCommandV1(paths.mount,paths.image,false);return run(command.program,command.args);
 };
 let release:(()=>void)|undefined;
 try{
  release=lockV1(paths.lock,ports,limits);
  for(let step=0;step<8;step++){
   const next=landOverlayVolumeNextV1(platform,landOverlayVolumeObserveV1(home,ports,limits),limits);
   if(next==="ready")return done(paths.mount);
   let result:Readonly<{status:number|null;output:string}>={status:0,output:""};
   if(next==="create"){const seed=mkdtempSync(join(tmpdir(),"semio-lv-seed-"));try{landOverlayVolumeMarkV1(seed,limits);result=run(limits.create.program,limits.create.arguments.map(argument=>fill(argument,{megabytes:String(limits.maximumBytes/1048576),volumeName:limits.volumeName,uid:String(process.getuid?.()??0),gid:String(process.getgid?.()??0),seed,image:paths.image})));}finally{rmSync(seed,{recursive:true,force:true});}}
   else if(next==="attach"){mkdirSync(paths.mount,{recursive:true});result=attach();}
   else if(next==="mark"){
    if(landOverlayVolumeMarkV1(paths.mount,limits).length)return done(existsSync(join(paths.mount,limits.identity))?paths.mount:undefined);
    const detached=detachDiskImageV1({image:paths.image,mount:paths.mount,force:"never"},{run:(program,args)=>{const ran=run(program,args);return{status:ran.status,stdout:ran.output,message:ran.output.trim().split("\n")[0]??""};}});
    result={status:detached.detached?0:detached.status??1,output:detached.message??""};
    if(result.status===0)result=attach();
    else return done(paths.mount);
   }
   if(result.status!==0)throw Error(next+" failed: "+result.output.trim().slice(0,200));
  }
  throw Error("overlay volume did not settle");
 }catch(error){
  (ports.notice??((line:string)=>{process.stderr.write(line+"\n");}))(text(limits.texts.unavailable,{reason:(error as Error).message}));
  return undefined;
 }finally{release?.();}
}

/** 🏠️ The volume of the real home folder of this user: a folder given as home (a test, another account) never mounts a volume and keeps the plain overlay base. */
export function landOverlayVolumeOfHomeV1(home:string):string|undefined{
 try{return realpathSync(home)===realpathSync(homedir())?landEnsureOverlayVolumeV1(home):undefined;}catch{return undefined;}
}

/** 🗂️ The mount point of the volume an overlay path lies on: the nearest ancestor that carries the identity file, `undefined` for an overlay on any other volume. */
export function landOverlayVolumeOfV1(path:string,limits:LandOverlayVolumePolicyV1=rules):string|undefined{
 for(let at=dirname(path);;at=dirname(at)){
  if(existsSync(join(at,limits.identity)))return at;
  if(dirname(at)===at)return undefined;
 }
}

/** 🏷️ The folder name of one overlay base on the volume: four hex digits of the checkout and the cache folder a caller chose, so every checkout and every chosen cache keeps a base of its own. */
export const landOverlayVolumeBaseNameV1=(root:string,chosen:string|undefined):string=>createHash("sha256").update(chosen===undefined?root:chosen+"\n"+root).digest("hex").slice(0,4);

/** 📍️ The overlay base of a checkout on the volume: `<mount>/o/<4 hex>`. */
export const landOverlayVolumeBaseV1=(mount:string,root:string,chosen:string|undefined,limits:LandOverlayVolumePolicyV1=rules):string=>join(mount,limits.bases,landOverlayVolumeBaseNameV1(root,chosen));

/** 🪞️ The two ports an overlay build clones with: one clones a folder and one brings a warm clone up to date. */
export type LandMirrorPortsV1=Readonly<{clone:(source:string,target:string,signal?:AbortSignal)=>Promise<void>;update:(source:string,target:string,signal?:AbortSignal)=>Promise<void>;spawn:(command:string,args:readonly string[],options:Readonly<{signal?:AbortSignal}>)=>Promise<Readonly<{status:number|null;output:string}>>;alive?:(pid:number)=>boolean;sleep?:(milliseconds:number,signal?:AbortSignal)=>Promise<void>}>;

const lockAsync=async(path:string,ports:LandMirrorPortsV1,limits:LandOverlayVolumePolicyV1,signal?:AbortSignal):Promise<()=>void>=>{
 const isAlive=ports.alive??standing,started=Date.now();
 for(;;){
  if(signal?.aborted)throw Error("cancelled");
  try{mkdirSync(path);writeFileSync(join(path,"pid"),String(process.pid));return ()=>rmSync(path,{recursive:true,force:true});}
  catch(error){if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error;}
  let pid=0;try{pid=Number(readFileSync(join(path,"pid"),"utf8"));}catch{}
  const fresh=pid===0&&Date.now()-(()=>{try{return statSync(path).mtimeMs;}catch{return 0;}})()<limits.wait.freshLockMilliseconds;
  if(!fresh&&!(pid>0&&pid!==process.pid&&isAlive(pid))){rmSync(path,{recursive:true,force:true});continue;}
  if(Date.now()-started>limits.wait.mirrorMilliseconds)throw Error(text(limits.texts.busy,{directory:path}));
  await(ports.sleep??((milliseconds:number)=>new Promise<void>(finish=>setTimeout(finish,milliseconds))))(limits.wait.pollMilliseconds,signal);
 }
}

/** 🪞️ Routes the clones of an overlay build through a mirror of the checkout that sits on the same volume as the overlay: a clone cannot cross volumes (it would copy every byte, once per overlay), so the mirror is brought up to date from the live tree (a first copy keeps the modification times, later runs write only what changed) and every overlay is an APFS clone of the mirror, whose file creations and removals the volume does not journal. Builds take the mirror one folder at a time under a lock folder, so a refresh never tears a clone. An overlay that does not lie on the overlay volume, or a folder outside the checkout, passes through unchanged.
 */
export function landMirroredPortsV1(root:string,overlay:string,ports:LandMirrorPortsV1,limits:LandOverlayVolumePolicyV1=rules):Readonly<{clone:LandMirrorPortsV1["clone"];update:LandMirrorPortsV1["update"]}>{
 const mount=landOverlayVolumeOfV1(overlay,limits);
 if(mount===undefined)return {clone:ports.clone,update:ports.update};
 const mirror=join(mount,limits.mirror+landOverlayVolumeBaseNameV1(root,undefined)),real=realpathSync(root);
 const place=(source:string):string|undefined=>{const inside=relative(real,source);return inside===""||inside.startsWith(".."+sep)||inside===".."||isAbsolute(inside)?undefined:join(mirror,inside);};
 const through=async(source:string,signal:AbortSignal|undefined,use:(copy:string)=>Promise<void>):Promise<void>=>{
  const copy=place(source);
  if(copy===undefined)return use(source);
  mkdirSync(mirror,{recursive:true});
  const release=await lockAsync(mirror+".lock",ports,limits,signal);
  try{
   if(existsSync(copy))await ports.update(source,copy,signal);
   else{mkdirSync(dirname(copy),{recursive:true});const run=await ports.spawn("cp",["-pcR",source,copy],{...signal===undefined?{}:{signal}});if(run.status!==0)throw Error("mirror copy failed: "+run.output.trim().slice(0,200));}
   await use(copy);
  }finally{release();}
 };
 return {
  clone:(source,target,signal)=>through(source,signal,copy=>ports.clone(copy,target,signal)),
  update:(source,target,signal)=>through(source,signal,copy=>ports.update(copy,target,signal))
 };
}
