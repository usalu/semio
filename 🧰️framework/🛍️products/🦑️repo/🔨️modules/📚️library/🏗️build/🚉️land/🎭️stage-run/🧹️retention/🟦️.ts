import {lstatSync} from "node:fs";
import {basename,dirname,join} from "node:path";
import {landOverlayMarkerV1} from "../../🪟️overlay/🟦️.ts";
import {landOverlaySlotNamesV1} from "../../🪟️overlay/🎰️slots/🟦️.ts";
import {physicalLockBackendV1,preparePersistentPhysicalLockV1,type PhysicalLockBackendV1} from "../../../../../../../../🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import {STAGE_SYNC_POLICY_V1} from "../🔁️change-sync/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {refuseStageRunV1} from "../📖️texts/🟦️.ts";

const protocol=schema.definitions.Protocol.const;
const escape=(text:string):string=>text.replace(/[.*+?^${}()|[\]\\]/gu,"\\$&");
const forms=[protocol.realSuffix,protocol.writerLockSuffix,STAGE_SYNC_POLICY_V1.manifestSuffix],form=new RegExp("^("+escape(protocol.prefix)+"[A-Za-z0-9._-]+-[0-9a-f]{"+protocol.hashCharacters+"})("+forms.map(escape).join("|")+"(?:\\."+"[0-9]+)?)?$","u");

/** 🏷️ The overlay a file or folder of the overlay base belongs to: the overlay itself or one of its siblings (`.real` set-aside folders, the `.lock` of the writer, the `.sync.json` manifest with its temporary files); `undefined` for anything else. */
export function stageOverlayPartsV1(name:string):Readonly<{stem:string;form:string|undefined}>|undefined{
 const match=form.exec(name);
 return match===null?undefined:Object.freeze({stem:match[1]!,form:match[2]});
}

/** 🔒️ Holds the writer of one overlay until release or process exit. */
export function stageOverlayLockV1(overlay:string):()=>void{
 const writer=preparePersistentPhysicalLockV1(overlay+protocol.writerLockSuffix);
 try{
  if(!writer.tryLock("exclusive"))throw refuseStageRunV1("refused","overlay.busy",{overlay});
  writer.verify();
  return writer.close;
 }catch(error){writer.close();throw error;}
}

/** 🔒️ What the kernel says of a writer lock file: `free` (absent, or taken and released at once), `held` (a live run has it) or `unknown` (it cannot be probed on this host, so nothing may be assumed). */
export type StageOverlayLockStateV1="free"|"held"|"unknown";

/** 🔬️ Probes the persistent writer lock of one overlay with the kernel lock that `stageOverlayLockV1` takes (flock, `LockFileEx`), never with file times: the file is opened without being created, locked without waiting and released again, so a held lock is seen whoever holds it, a crashed holder leaves none behind, and a file that does not exist is free.
 * @see stageOverlayLockV1 */
export function stageOverlayLockStateV1(lock:string,backend:()=>PhysicalLockBackendV1=physicalLockBackendV1):StageOverlayLockStateV1{
 if(lstatSync(lock,{throwIfNoEntry:false})===undefined)return "free";
 let probe:PhysicalLockBackendV1;
 try{probe=backend();}catch{return "unknown";}
 try{probe.retain(lock);return probe.tryLock("exclusive")?"free":"held";}catch(error){return (error as NodeJS.ErrnoException).code==="ENOENT"?"free":"unknown";}finally{probe.close();}
}

/** 🛡️ Names what holds one unit of the overlay base (`<base>/st-…`): the writer lock of its overlay while a run holds it (also for the `.lock`, the manifest and the set-aside folder, which are the overlay's), an overlay that cannot be probed, and, when the unit is about to be removed (`removing`), the overlay itself for the `.lock` and the manifest while it still exists, so a sibling never goes before its overlay. Planning leaves that last rule out, because the overlay and its siblings are planned together. */
export function stageOverlayHolderV1(unit:string,probe:(lock:string)=>StageOverlayLockStateV1=stageOverlayLockStateV1,removing:boolean=true):string|undefined{
 const parts=stageOverlayPartsV1(basename(unit));
 if(parts===undefined)return undefined;
 const directory=dirname(unit),state=probe(join(directory,parts.stem+protocol.writerLockSuffix));
 if(state==="held")return "lock:"+parts.stem;
 if(state==="unknown")return "lock:unprobeable";
 if(removing&&parts.form!==undefined&&parts.form!==protocol.realSuffix&&lstatSync(join(directory,parts.stem),{throwIfNoEntry:false})!==undefined)return "overlay:"+parts.stem;
 return undefined;
}

/** 🪪️ Whether the land or stage tool made this entry of an overlay base, the only kind a cleanup may remove unnamed: a folder with a name the tool gives (a stage overlay, its set-aside folder or a warm slot) AND the tool's mark (the writer lock or sync manifest beside it, or the finished-clone marker inside), or a lock or manifest whose overlay is gone. A name alone or a mark alone proves nothing: a hand copy of an overlay carries its marker.
 * @see ../../🪟️overlay/🟦️.ts landOverlayMarkerV1 */
export function toolOverlayV1(base:string,name:string):boolean{
 const found=lstatSync(join(base,name),{throwIfNoEntry:false}),parts=stageOverlayPartsV1(name);
 if(found===undefined)return false;
 if(!found.isDirectory())return found.isFile()&&parts?.form!==undefined&&parts.form!==protocol.realSuffix&&lstatSync(join(base,parts.stem),{throwIfNoEntry:false})===undefined;
 const stem=parts!==undefined&&(parts.form===undefined||parts.form===protocol.realSuffix)?parts.stem:landOverlaySlotNamesV1().includes(name)?name:undefined;
 return stem!==undefined&&[join(base,stem+protocol.writerLockSuffix),join(base,stem+STAGE_SYNC_POLICY_V1.manifestSuffix),join(base,name,landOverlayMarkerV1)].some(path=>lstatSync(path,{throwIfNoEntry:false})?.isFile()===true);
}
