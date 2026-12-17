/** 📌️ One waiting unit as the pin of the drainer sees it: its spool name (the tiebreak), when it was queued (oldest first) and the host-store objects it needs with their sizes. */
export type PinJobV1=Readonly<{name:string;queuedMs:number;objects:readonly Readonly<{sha256:string;bytes:number}>[]}>;

/** 📌️ The bounds of one pin: at most `maximumJobs` units, `maximumBytes` of distinct objects, and none older than `maximumAgeMilliseconds` (the age at which the drainer drops a unit anyway). */
export type PinBoundsV1=Readonly<{maximumJobs:number;maximumBytes:number;maximumAgeMilliseconds:number}>;

/** 📌️ The units whose objects a spool pin holds at `nowMs`: walking the spool oldest first (the drain order), a unit is held when it is not expired, names at least one object and its objects that no earlier unit holds fit in `maximumBytes`, until `maximumJobs` units are held; every other unit is released, so a fleet cache that stays away for a day never keeps more than the bound of the host store alive. The digests are the union of the held units.
 * @see ../🧬️schema/🔣️.json uploader.pinMaximumJobs, uploader.pinMaximumBytes
 * @see ./🧪️tests/🔣️.json */
export function planSpoolPinV1(jobs:readonly PinJobV1[],bounds:PinBoundsV1,nowMs:number):Readonly<{names:readonly string[];digests:readonly string[];bytes:number}>{
 const names:string[]=[],held=new Map<string,number>();let bytes=0;
 for(const job of [...jobs].sort((left,right)=>left.queuedMs-right.queuedMs||(left.name<right.name?-1:left.name>right.name?1:0))){
  if(names.length>=bounds.maximumJobs)break;
  if(nowMs-job.queuedMs>bounds.maximumAgeMilliseconds||job.objects.length===0)continue;
  const added=new Map<string,number>();for(const object of job.objects)if(!held.has(object.sha256))added.set(object.sha256,object.bytes);
  let extra=0;for(const size of added.values())extra+=size;
  if(bytes+extra>bounds.maximumBytes)continue;
  for(const [sha256,size] of added)held.set(sha256,size);bytes+=extra;names.push(job.name);
 }
 return {names,digests:[...held.keys()].sort(),bytes};
}
