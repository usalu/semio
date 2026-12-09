import {spawnSync} from "node:child_process";
import {chmodSync,existsSync,lstatSync,mkdirSync,readFileSync,readdirSync,realpathSync,statSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {fileURLToPath} from "node:url";

/** 🖼️ The fixed images of the build caches (`.cache/b/<id>/fixed.dmg`) exist on macOS only; every other platform keeps those caches in plain directories, so there is nothing to attach there.
 * @see https://ss64.com/mac/diskutil.html */
export const fixedImagesPlatformV1="darwin";
const PROGRAM="/usr/sbin/diskutil",ARGUMENTS=["image","attach","--nobrowse","--mountOptions","owners","--mountPoint"],INFO="/usr/bin/hdiutil",CONVERT="/usr/bin/plutil";
const SCHEMA=JSON.parse(readFileSync(fileURLToPath(new URL("./🧬️schema/🔣️.json",import.meta.url)),"utf8")).definitions;
/** 📐️ The declared bounds of one attach: timeout per attempt, attempts, back-off steps, the busy markers and the retryable refusal codes.
 * @see ./🧬️schema/🔣️.json */
export const fixedImagePolicyV1=SCHEMA.Policy.const;
const POLICY=fixedImagePolicyV1,TEXTS=SCHEMA.Texts.const;
const fill=(entry,values)=>["en","de"].map(language=>entry[language].replace(/\{(\w+)\}/gu,(_,name)=>{const value=values[name];return typeof value==="function"?value(language):value;})).join(" / ");
/** 🏷️ The typed refusal of one failed attach: `attach-timeout` (the system program did not answer in time), `attach-busy` (it said the image is busy) or `attach-refused` (anything else, never retried). */
export const fixedImageCodeV1=ran=>ran.timedOut===true?"attach-timeout":POLICY.busyTexts.some(text=>String(ran.message??"").includes(text))?"attach-busy":"attach-refused";
/** 🔕️ Ensures the declared marker files (`markers` of the policy: `.fseventsd/no_log` keeps the event daemon from journaling the volume, `.metadata_never_index` keeps Spotlight from indexing it) below a mounted volume root, creating the service directory when absent; idempotent, never follows a link, never throws: it answers what it created, what was there and what failed with the system code. The same list and result as `ensureNativeImageVolumeMarkersV1` of the native image storage.
 * @see ../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🤫️silence/🟦️.ts */
export function ensureFixedImageMarkersV1(root){
 const created=[],present=[],failed=[],state=path=>{try{const row=lstatSync(path);return row.isSymbolicLink()?"other":row.isFile()&&row.nlink===1?"file":row.isDirectory()?"directory":"other";}catch(error){if(error?.code==="ENOENT")return"absent";throw error;}};
 try{const found=state(root);if(found!=="directory")return{created,present,failed:[{path:root,code:found==="absent"?"ENOENT":"ENOTDIR"}]};}catch(error){return{created,present,failed:[{path:root,code:error?.code??"EIO"}]};}
 for(const marker of POLICY.markers){
  const parts=marker.split("/"),file=parts.pop(),directory=join(root,...parts);
  try{
   if(parts.length&&state(directory)==="absent"){mkdirSync(directory,{mode:POLICY.markerDirectoryMode});chmodSync(directory,POLICY.markerDirectoryMode);}
   if(parts.length&&state(directory)!=="directory"){failed.push({path:marker,code:"EEXIST"});continue;}
   const path=join(directory,file),found=state(path);
   if(found==="file"){present.push(marker);continue;}
   if(found!=="absent"){failed.push({path:marker,code:"EEXIST"});continue;}
   writeFileSync(path,"",{flag:"wx",mode:POLICY.markerMode});created.push(marker);
  }catch(error){failed.push({path:marker,code:error?.code??"EIO"});}
 }
 return{created,present,failed};
}
const pause=milliseconds=>{Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,milliseconds);};
const alive=pid=>{try{process.kill(pid,0);return true;}catch(error){return error?.code==="EPERM";}};

/** 🗂️ Lists the fixed images below `.cache/b` of a worktree whose mount directory `m` exists, the dependency image `d` first (the sealed door needs it before anything else). */
export function fixedImagesV1(root){
 const base=join(resolve(root),".cache","b");let names=[];
 try{names=readdirSync(base).filter(name=>/^[a-z0-9]+$/u.test(name));}catch{return[];}
 return names.sort((a,b)=>(a==="d"?-1:b==="d"?1:a<b?-1:1)).flatMap(name=>{const image=join(base,name,"fixed.dmg"),mount=join(base,name,"m");return existsSync(image)&&existsSync(mount)?[{name,image,mount,record:join(base,name,"image.json")}]:[];});
}
/** 🔎️ Whether a mount point is a mounted volume in `mount` output. */
export const mountedInV1=(table,mount)=>table.split("\n").some(line=>line.includes(" on "+mount+" ("));
/** 🛡️ Whether the image still is the image its record names (inode), so a foreign file is never mounted. */
export function fixedImageRecordedV1(image,record){try{return String(statSync(image,{bigint:true}).ino)===String(JSON.parse(readFileSync(record,"utf8")).ino);}catch{return false;}}
const run=(program,args,milliseconds,input)=>spawnSync(program,args,{encoding:"utf8",timeout:milliseconds,killSignal:"SIGKILL",...input===undefined?{}:{input}});
const system=()=>({
 mountTable:()=>{const ran=spawnSync("/sbin/mount",[],{encoding:"utf8"});return ran.status===0?ran.stdout:"";},
 markers:ensureFixedImageMarkersV1,
 attach:(mount,image,fallback)=>{const ran=fallback?run(INFO,[...POLICY.fallbackArguments,mount,image],POLICY.attachTimeoutMilliseconds):run(PROGRAM,[...ARGUMENTS,mount,image],POLICY.attachTimeoutMilliseconds);return{ok:ran.status===0,timedOut:ran.error?.code==="ETIMEDOUT",message:String(ran.stderr||ran.stdout||ran.error?.message||"").trim().split("\n")[0]??""};},
 stale:image=>{
  const info=run(INFO,["info","-plist"],POLICY.infoTimeoutMilliseconds);if(info.status!==0)return[];
  const json=run(CONVERT,["-convert","json","-o","-","-"],POLICY.infoTimeoutMilliseconds,info.stdout);if(json.status!==0)return[];
  try{return(JSON.parse(json.stdout).images??[]).filter(row=>row["image-path"]===image&&Number.isInteger(row["hdid-pid"])).map(row=>({device:String(row["system-entities"]?.[0]?.["dev-entry"]??""),pid:row["hdid-pid"]})).filter(row=>row.device!=="");}catch{return[];}
 },
 detachForce:device=>{const ran=run(INFO,["detach",device,"-force"],POLICY.detachTimeoutMilliseconds);return{ok:ran.status===0,message:String(ran.stderr||ran.stdout||ran.error?.message||"").trim().split("\n")[0]??""};},
 wedged:()=>run(PROGRAM,[...POLICY.probeArguments],POLICY.probeMilliseconds).error?.code==="ETIMEDOUT",
 alive,sleep:pause
});
/** 🔌️ Attaches the detached fixed images of a worktree (all, or the named ones) the way the storage layer does (`diskutil image attach --nobrowse --mountOptions owners --mountPoint`); an attached image, a mount directory that holds files, or an image that is not the recorded one is left alone. A busy or hung attach (declared timeout per attempt) is retried with the declared back-off; before each retry the stale attachments of the same image whose owner process is dead are force-detached (a live owner is never touched), and an attach that finished late counts as attached. A failure ends with a typed `code` (`attach-timeout`, `attach-busy`, `attach-refused`). Every mounted image, attached now or already present, gets the declared markers (`ensureFixedImageMarkersV1`) so the event daemon and Spotlight stay off it. Idempotent and safe to run on every login. The ports replace the system in tests; `say` receives each retry and forced detach at once.
 * @see ./🧬️schema/🔣️.json */
export function attachFixedImagesV1(root,options={}){
 const platform=options.platform??process.platform,result={attached:[],present:[],failed:[],forced:[],retries:[]};
 if(platform!==fixedImagesPlatformV1)return result;
 const ports={...system(),...options.ports},only=options.only,say=options.say??(()=>{});
 let wedged;let table=ports.mountTable();const real=(()=>{try{return realpathSync(resolve(root));}catch{return resolve(root);}})();
 for(const row of fixedImagesV1(root)){
  if(only&&!only.includes(row.name))continue;
  const mount=join(real,".cache","b",row.name,"m"),image=join(real,".cache","b",row.name,"fixed.dmg");
  if(mountedInV1(table,mount)){ports.markers(mount);result.present.push(row.name);continue;}
  if(!fixedImageRecordedV1(row.image,row.record)){result.failed.push({name:row.name,code:"attach-refused",message:"the image is not the recorded one / das Abbild ist nicht das aufgezeichnete"});continue;}
  try{if(readdirSync(row.mount).length){result.failed.push({name:row.name,code:"attach-refused",message:"the mount directory holds files / das Einhängeverzeichnis enthält Dateien"});continue;}}catch{}
  let fallback=(wedged??=ports.wedged());
  for(let attempt=0;;attempt++){
   const ran=ports.attach(mount,image,fallback);
   if(ran.ok){result.attached.push(row.name);table=ports.mountTable();if(mountedInV1(table,mount))ports.markers(mount);break;}
   table=ports.mountTable();
   if(mountedInV1(table,mount)){ports.markers(mount);result.attached.push(row.name);break;}
   const code=fixedImageCodeV1(ran);
   if(code==="attach-timeout")fallback=true;
   if(!POLICY.retryableCodes.includes(code)||attempt+1>=POLICY.maximumAttempts){result.failed.push({name:row.name,code,message:ran.message});break;}
   for(const stale of ports.stale(image)){
    if(ports.alive(stale.pid))continue;
    if(ports.detachForce(stale.device).ok){const entry={name:row.name,device:stale.device,pid:stale.pid};result.forced.push(entry);say(fill(TEXTS.forced,entry));}
   }
   const seconds=POLICY.backoffMilliseconds[Math.min(attempt,POLICY.backoffMilliseconds.length-1)]/1000,entry={name:row.name,attempt:attempt+1,attempts:POLICY.maximumAttempts,seconds,message:ran.message};
   result.retries.push(entry);say(fill(TEXTS.retrying,entry));
   ports.sleep(seconds*1000);
  }
 }
 return result;
}
/** 📣️ The bilingual lines that report an attach result (nothing when nothing happened): the attached images and each failure (the retries and forced detaches were said at once through `say`) with its typed code. */
export function fixedImagesNoticesV1(result){
 const typed=row=>language=>row.code==="attach-refused"||TEXTS.codes[row.code]===undefined?row.message:TEXTS.codes[row.code][language].replace("{seconds}",String(POLICY.attachTimeoutMilliseconds/1000)).replace("{attempts}",String(POLICY.maximumAttempts))+(row.message?" ("+row.message+")":"");
 return[...result.attached.length?[fill(TEXTS.attached,{names:result.attached.join(", ")})]:[],...result.failed.map(row=>fill(TEXTS.failed,{name:row.name,message:typed(row)}))];
}
/** 🪢️ Whether `node_modules` of a worktree is a link whose target is gone: the sign of a detached dependency image. */
export function danglingModulesV1(root){const path=join(resolve(root),"node_modules");try{if(!lstatSync(path).isSymbolicLink())return false;statSync(path);return false;}catch(error){return error?.code==="ENOENT"&&(()=>{try{lstatSync(path);return true;}catch{return false;}})();}}
