import {createHash} from "node:crypto";
import {copyFileSync,lstatSync,mkdirSync,readFileSync,renameSync,rmSync} from "node:fs";
import {dirname,isAbsolute,join} from "node:path";
import {snapshotEnumerateV1,snapshotFingerprintV1,snapshotStatV1} from "../🟦️.ts";
import {type SnapshotPolicyV1} from "../🪨️lane-store/🟦️.ts";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";
import {FIXTURE_UPDATE_SWITCH_V1,fixtureModeV1} from "../../../../../../../🔨️modules/🧪️test/🧫️fixture-update/🟦️.ts";

const place=(root:string,path:string):string=>join(root,...path.split("/"));
const bytes=(left:string,right:string):number=>Buffer.compare(Buffer.from(left),Buffer.from(right));
const hashOf=(file:string):string|null=>{try{return createHash("sha256").update(readFileSync(file)).digest("hex");}catch{return null;}};
const printOf=(file:string):string|null=>{const stat=snapshotStatV1(file);return stat===undefined?null:snapshotFingerprintV1(stat);};

/** 🥂️ The switch that marks a run as a bless run (fixtures rewritten on purpose): the one fixture update switch when it is on, nothing for an ordinary run.
 * @see ../../../../../../../🔨️modules/🧪️test/🧫️fixture-update/🔣️.json `definitions.Switch` */
export const snapshotBlessSwitchV1=(environment:NodeJS.ProcessEnv):string|undefined=>fixtureModeV1(environment)==="update"?FIXTURE_UPDATE_SWITCH_V1.environment:undefined;

/** 🛂️ What happens to one rewritten file: `publish` it, `same` the live file already holds it, `conflict` the live file changed since the snapshot was taken (or appeared or vanished), `refused` the path is not a safe source path. */
export type BlessDecisionV1="publish"|"same"|"conflict"|"refused";

/** 🛂️ Decides from the safety of the path, the content hash of the rewritten file, the live hash now (`null`: absent), the identity the live file had at capture (`null`: it did not exist) and its identity now. */
export function blessDecisionV1(row:Readonly<{safe:boolean;after:string;live:string|null;frozenPrint:string|null;livePrint:string|null}>):BlessDecisionV1{
 if(!row.safe)return "refused";
 if(row.live===row.after)return "same";
 if(row.live===null||row.livePrint===null)return row.frozenPrint===null?"publish":"conflict";
 return row.frozenPrint!==null&&row.livePrint===row.frozenPrint?"publish":"conflict";
}

/** 🧱️ Whether a checkout-relative path (`/`) names a place inside the declared source roots: no empty, dot or dotdot segment, no backslash, drive or absolute form, and its first folder is a declared root (a file of the checkout root has none). */
export function blessPathSafeV1(path:string,roots:readonly string[]):boolean{
 if(path===""||isAbsolute(path)||/[\\:\0]/u.test(path)||path.startsWith("/"))return false;
 const parts=path.split("/");
 if(parts.some(part=>part===""||part==="."||part===".."))return false;
 return parts.length===1||roots.includes(parts[0]!);
}

const physicalV1=(root:string,path:string,leafLinkOk:boolean):boolean=>{
 let directory=root;
 const parts=path.split("/");
 for(const [index,part] of parts.entries()){
  directory=join(directory,part);
  const info=lstatSync(directory,{throwIfNoEntry:false});
  if(info===undefined)return true;
  const leaf=index===parts.length-1;
  if(info.isSymbolicLink())return leaf&&leafLinkOk;
  if(leaf?!info.isFile():!info.isDirectory())return false;
 }
 return true;
};

/** 🏁️ What the write-back did: the files published with their new live hash, the files the live tree already held, the files whose live version changed meanwhile, the paths refused. */
export type BlessResultV1=Readonly<{published:ReadonlyMap<string,string>;same:readonly string[];conflicts:readonly string[];refused:readonly string[]}>;

/** 🥂️ Writes rewritten snapshot files back to the live tree, each atomically (a hidden file beside the target, then a rename), only when the live file still has the identity it had at capture; the snapshot copy is put back to the frozen content (the old live file, or removal for a new file), so the lane still equals its digest. A conflict, a refused path or any failure on one file leaves the live file alone and never stops the other files. */
export function blessPublishV1(request:Readonly<{liveRoot:string;snapshotRoot:string;paths:readonly string[];frozen:ReadonlyMap<string,string>;roots:readonly string[];maximumBytes:number}>):BlessResultV1{
 const published=new Map<string,string>(),same:string[]=[],conflicts:string[]=[],refused:string[]=[];
 for(const path of [...new Set(request.paths)].sort(bytes)){
  const safe=blessPathSafeV1(path,request.roots)&&physicalV1(request.liveRoot,path,false)&&physicalV1(request.snapshotRoot,path,false);
  const inside=place(request.snapshotRoot,path),outside=place(request.liveRoot,path),restore=`${inside}.bless-${process.pid}`,temporary=`${outside}.bless-${process.pid}`;
  try{
   const info=safe?lstatSync(inside,{throwIfNoEntry:false}):undefined;
   const fit=safe&&info!==undefined&&info.isFile()&&info.size<=request.maximumBytes;
   const after=fit?hashOf(inside):null;
   const decision=blessDecisionV1({safe:fit&&after!==null,after:after??"",live:fit?hashOf(outside):null,frozenPrint:request.frozen.get(path)??null,livePrint:fit?printOf(outside):null});
   if(decision==="refused"){refused.push(path);continue;}
   if(decision==="same"){same.push(path);continue;}
   if(decision==="conflict"){conflicts.push(path);continue;}
   const before=printOf(outside),existed=before!==null;
   mkdirSync(dirname(outside),{recursive:true});
   copyFileSync(inside,temporary);
   if(existed)copyFileSync(outside,restore);
   if(printOf(outside)!==before){rmSync(temporary,{force:true});rmSync(restore,{force:true});conflicts.push(path);continue;}
   renameSync(temporary,outside);
   if(existed)renameSync(restore,inside);else rmSync(inside,{force:true});
   published.set(path,after!);
  }catch{rmSync(temporary,{force:true});rmSync(restore,{force:true});conflicts.push(path);}
 }
 return {published,same,conflicts,refused};
}

/** 🔎️ The files of the snapshot's source closure written since the command started (modification time not older than the start minus the slack): the rewritten and the new regular files, never links, never the lock files the command may rewrite on its own (those are settled by their own write-back). Sorted by UTF-8 bytes. */
export function blessChangedV1(request:Readonly<{snapshotRoot:string;heavyMembers:readonly string[];sinceMs:number}>,limits:SnapshotPolicyV1):readonly string[]{
 const since=BigInt(Math.max(0,Math.floor(request.sinceMs-limits.bless.slackMilliseconds)))*1_000_000n,own=new Set(limits.ownWrites.names),found:string[]=[];
 for(const [path,stat] of snapshotEnumerateV1(request.snapshotRoot,request.heavyMembers,limits))if(stat.link===undefined&&stat.mtimeNs>=since&&!own.has(path.slice(path.lastIndexOf("/")+1)))found.push(path);
 return found.sort(bytes);
}

/** 🥂️ The write-back of one finished bless run: the rewritten source files of the snapshot are published to the live tree by {@link blessPublishV1}, within the declared source roots only. More rewritten files than the policy bound publish nothing and fail.
 * @see ../🔣️.json `bless` */
export function snapshotBlessWritebackV1(request:Readonly<{liveRoot:string;snapshotRoot:string;heavyMembers:readonly string[];sinceMs:number;frozen:ReadonlyMap<string,string>;roots:readonly string[]}>,limits:SnapshotPolicyV1):BlessResultV1{
 const paths=blessChangedV1(request,limits);
 if(paths.length>limits.bless.maximumFiles)throw refuseBuildV1("invalid","snapshot.rewritten-files-exceed-the-bound-of",{count:paths.length,maximumFiles:String(limits.bless.maximumFiles)});
 return blessPublishV1({liveRoot:request.liveRoot,snapshotRoot:request.snapshotRoot,paths,frozen:request.frozen,roots:request.roots,maximumBytes:limits.bless.maximumBytes});
}
