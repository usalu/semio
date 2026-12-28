/** 💿️ Disk images a test left attached inside an overlay or a checkout sandbox. An image is detached only through the guarded detach, and only when its file and its mount both lie below the sandbox; a volume that stays is left where it is. */
import {existsSync,realpathSync} from "node:fs";
import {join,sep} from "node:path";
import {attachedDiskImagesV1,detachDiskImageGuardedV1,detachStrandedDiskImagesV1,mayHoldDiskImageV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🏖️sandbox/🖼️images/🟦️.ts";

export type StageImagesPortsV1=Readonly<{may?:(folder:string)=>boolean;list?:typeof attachedDiskImagesV1;detach?:(mount:string,image:string,root:string)=>boolean;alive?:(pid:number)=>boolean}>;

/** 🧲️ Releases the images of an overlay before anything in it is removed or renamed, and answers the mount points that are still below it afterwards. An overlay with such a mount is not to be touched: neither cleaned nor renamed. */
export function stageImagesHeldV1(overlay:string,ports:StageImagesPortsV1={}):readonly string[]{
 let real:string;try{real=realpathSync(overlay);}catch{return [];}
 const sandbox=join(real,".cache","test-sandbox");
 if(!(ports.may??mayHoldDiskImageV1)(sandbox))return [];
 const list=ports.list??attachedDiskImagesV1,detach=ports.detach??((mount:string,image:string,root:string)=>detachDiskImageGuardedV1(mount,{image,root}));
 const mounted=()=>list().filter(row=>row.target.startsWith(real+sep));
 const found=mounted();
 for(const row of found)if(row.image.startsWith(sandbox+sep)&&row.target.startsWith(sandbox+sep))detach(row.target,row.image,sandbox);
 return found.length?mounted().map(row=>row.target):[];
}

/** 🧟️ After a test was ended by a limit or a signal: detaches the images of the sandboxes below the checkout whose owner process is gone. A killed process runs no exit hook, so whoever ended it does this. A sandbox without an owner record, or with a live owner, is left alone. */
export function releaseKilledTestImagesV1(checkout:string,ports:StageImagesPortsV1={}):readonly string[]{
 const parent=join(checkout,".cache","test-sandbox");
 if(!existsSync(parent)||!(ports.may??mayHoldDiskImageV1)(parent))return [];
 try{return detachStrandedDiskImagesV1(parent,{graceMilliseconds:Number.POSITIVE_INFINITY,...ports.alive?{alive:ports.alive}:{},...ports.list?{attached:ports.list}:{},...ports.detach?{detach:(mount:string,image:string)=>ports.detach!(mount,image,parent)}:{}});}catch{return [];}
}
