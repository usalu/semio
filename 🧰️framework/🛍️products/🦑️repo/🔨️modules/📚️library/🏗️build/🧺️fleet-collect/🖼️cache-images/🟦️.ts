import{fleetCollectBothV1,FLEET_COLLECT_POLICY_V1,type FleetCollectClassOutcomeV1,type FleetCollectItemV1,type FleetCollectKeptV1}from"../🟦️.ts";
import type{CasCensusV1}from"../../🗄️cas/🧹️collector/🟦️.ts";
import{CACHE_GC_ACCOUNT_PREFIX_V1,cacheGcAccountOfV1}from"../../🧹️cache-gc/🧮️account/🟦️.ts";
import{formatDiskBytesV1}from"../../../../../../../🔨️modules/🏃️process/🏗️build/💽️disk/🟦️.ts";
import{nativeImageHostFloorBytesV1}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts";
import{machineHostReserveV1,machinePolicyV1}from"../../../⚡️caching/💾️storage/🧾️ledger/🎚️machine/🟦️.ts";

const I=FLEET_COLLECT_POLICY_V1.cacheImages;

/** 🖼️ The declared rule of the cache-image class: the arguments of the repository's own cache collection, the partitions whose image can be oversize, the image file and the longest run. */
export const CACHE_IMAGE_POLICY_V1=I;
/** 🖼️ One image that is larger than its platform returns freed blocks from: its partition and the host bytes its backing file holds; retiring it whole gives all of them back, evicting inside it gives none. */
export type CacheImageOversizeV1=Readonly<{partition:string;bytes:number}>;
/** 🖼️ What the class asks of the machine: the host volume (`null` = unreadable), the oversize images, the worker's `repo` and the start of one child that ends with its exit code and the tail of its output. */
/** 🔬️ One retired image that still holds host blocks: attached (its device and image path) or deleted while a process holds it open (the command and its process id). */
export type CacheImageHolderV1=Readonly<{partition:string;kind:"attached"|"held";detail:string}>;
/** 🔬️ The attached images whose image path lies under one of the directories (`hdiutil info` text: an `image-path` line opens a block that lists its `/dev/disk` devices until the next separator). Pure.
 * @see ../🧪️tests/🖼️cache-images/🟦️.ts */
export function cacheImageAttachedV1(text:string,directories:Readonly<Record<string,string>>):readonly CacheImageHolderV1[]{
 const rows:CacheImageHolderV1[]=[];let path:string|undefined,devices:string[]=[];
 const close=()=>{if(path!==undefined){const hit=Object.entries(directories).find(([,directory])=>path!.startsWith(directory.endsWith("/")?directory:directory+"/"));if(hit)rows.push({partition:hit[0],kind:"attached",detail:`${path} (${devices.join(", ")||"no device"})`});}path=undefined;devices=[];};
 for(const line of text.split("\n")){
  if(line.startsWith("====")){close();continue;}
  const image=/^image-path\s*:\s*(.+)$/.exec(line);if(image){path=image[1]!.trim();continue;}
  const device=/^(\/dev\/disk\d+)\b/.exec(line);if(device&&path!==undefined&&!devices.includes(device[1]!))devices.push(device[1]!);
 }
 close();return rows;
}
/** 🔬️ The processes that hold an image file open after it was deleted (`lsof -nP +L1` text: command, process id and the name of a row whose name has the image file and its deleted mark). Pure. */
export function cacheImageHeldV1(text:string,directories:Readonly<Record<string,string>>,imageName:string):readonly CacheImageHolderV1[]{
 const rows:CacheImageHolderV1[]=[];
 for(const line of text.split("\n")){
  const cells=line.trim().split(/\s+/);if(cells.length<10||!/^\d+$/.test(cells[1]!))continue;
  const name=cells.slice(9).join(" "),hit=Object.entries(directories).find(([,directory])=>name.startsWith(directory.endsWith("/")?directory:directory+"/")&&name.includes("/"+imageName));
  if(hit)rows.push({partition:hit[0],kind:"held",detail:`${cells[0]} ${cells[1]} ${name}`});
 }
 return rows;
}
export interface CacheImagePortsV1{
 store?():Promise<CasCensusV1|undefined>;
 volume():Readonly<{freeBytes:number;totalBytes:number}>|null;
 oversize():readonly CacheImageOversizeV1[];
 repo():string|undefined;
 holders?(partitions:readonly string[]):readonly CacheImageHolderV1[];
 exists?(path:string):boolean;
 start(program:string,args:readonly string[],environment:NodeJS.ProcessEnv,signal:AbortSignal):Promise<Readonly<{code:number|null;tail:string}>>;
}

/** 🖼️ The free bytes the host volume must keep, derived from the volume itself (the larger of the machine budget's reserve and the volume-scaled host floor of the image shard protocol, so the collection starts at the same free space at which a lane image is refused), so a 256 GB worker is judged by its disk and never by a number made for a larger one. Pure.
 * @see ../../../⚡️caching/💾️storage/🧾️ledger/🎚️machine/🟦️.ts */
export const cacheImageReserveBytesV1=(totalBytes:number|null):number=>Math.max(machineHostReserveV1(machinePolicyV1(),totalBytes),nativeImageHostFloorBytesV1(totalBytes??undefined),totalBytes===null?I.floorBytes:Math.min(I.floorBytes,Math.floor(totalBytes*I.floorShareOfVolume)));

/** 🖼️ How many host bytes the host volume lacks to its reserve: nothing at or above it. Pure. */
export const cacheImageMissingBytesV1=(volume:Readonly<{freeBytes:number;totalBytes:number}>):number=>Math.max(0,cacheImageReserveBytesV1(volume.totalBytes)-volume.freeBytes);

/** 🩺️ The words of a failed cache collection: the last lines of its output without the closing line of the run wrapper (`Run <id> ended with exit code <n>: output and log in <folder>`, which only names a folder on the worker and filled the whole message so far), the cause at the end of the output. Pure.
 * @see ../🧪️tests/🖼️cache-images/🟦️.ts */
export const cacheImageFailureV1=(tail:string):string=>tail.split("\n").map(line=>line.trim()).filter(line=>line!==""&&!/^Run \S+ ended with exit code /u.test(line)&&!/^Run \S+: output and log are kept/u.test(line)).slice(-6).join(" | ").slice(-600);

const UNITS_V1:Readonly<Record<string,number>>={B:1,KiB:2**10,MiB:2**20,GiB:2**30,TiB:2**40};
/** 🧾️ What the collection said about the images it did not retire: per image what it gave back by its own measurement, and the images it passed over, each with its line. Reads the English half of the lines of `../../🧹️cache-gc/🫳️give-back`. Pure.
 * @see ../🧪️tests/🖼️own-count/🟦️.ts */
export function cacheImageAccountV1(output:string):Readonly<{given:readonly Readonly<{partition:string;bytes:number}>[];passed:readonly Readonly<{partition:string;line:string}>[]}>{
 const given:{partition:string;bytes:number}[]=[],passed:{partition:string;line:string}[]=[];
 for(const line of output.split("\n").map(row=>row.split(" / ")[0]!.trim())){
  const change=/^Image (\S+) before -> after: .*, ([0-9]+(?:\.[0-9]+)?) (B|KiB|MiB|GiB|TiB) given back/u.exec(line);
  if(change){const bytes=Math.round(Number(change[2])*UNITS_V1[change[3]!]!);if(bytes>0)given.push({partition:change[1]!,bytes});else passed.push({partition:change[1]!,line});continue;}
  const over=/^Image (\S+?)(?: is busy| is no longer mounted| gave nothing back|: a command waits|: only )/u.exec(line);
  if(over)passed.push({partition:over[1]!,line});
 }
 return {given,passed};
}

const HOLDERS_V1=4;
/** 🗄️ Who holds the content store of this machine, from the counters its last collection wrote (no walk): the pinned, held, leased and linked bytes, what is free to go (ended leases, young and unreferenced objects) and the largest holders. Rows of a result, never a thing this class took or spared.
 * @see ../../🗄️cas/🧹️collector/🟦️.ts `CasCensusV1` */
export function cacheImageStoreRowsV1(census:CasCensusV1|undefined,nowMs:number):readonly FleetCollectItemV1[]{
 if(census===undefined)return[];
 const of=census.classes,row=(reason:string,names:readonly(keyof CasCensusV1["classes"])[]):FleetCollectItemV1=>({path:`content store: ${names.reduce((sum,name)=>sum+of[name].objects,0)} objects`,bytes:names.reduce((sum,name)=>sum+of[name].bytes,0),reason});
 return[{path:`content store: ${census.objects} objects, counted ${Math.max(0,Math.round((nowMs-census.atMs)/60000))} min ago`,bytes:census.bytes,reason:"content-store-total"},
  row("content-store-pinned",["pinned"]),row("content-store-held",["held"]),row("content-store-leased",["leased"]),row("content-store-linked",["linked"]),row("content-store-free",["expired","young","unreferenced"]),
  ...[...census.holders].sort((first,second)=>second.bytes-first.bytes).slice(0,HOLDERS_V1).map(holder=>({path:`${holder.kind} ${holder.label} (${holder.entries} entries)`,bytes:holder.bytes,reason:"content-store-holder"}))];
}

/** 🖼️ The collector of the class `cache-images`: the one thing the other classes cannot do, giving host blocks of the cache images back. The classes `unit-cache` and `content-store` evict inside an image; a fixed image larger than the limit its platform returns freed blocks from never gives them to the host, so a full disk stays full. While the host volume has at least its reserve this class keeps everything (`host-free-enough`). Below it, a run starts the worker's own `repo cache gc` (whole collection: the retirement of every oversize image with the bounded wait for a quiet moment, the eviction of stale lanes, targets and incremental sessions, the return of freed blocks), bounded and cancelled with the request, and answers what it won by its own count (the image files of the retired images, the give-back of the others, and what the collection says it removed from the content store and under the machine bounds; entries removed inside the declared areas are listed and not added, since their host bytes come back only through a give-back), never the change of the free space, which other writers move; that change is a figure of its own (`host-free-measured`); a dry run starts nothing and answers the host bytes of the oversize images that a run would give back.
 * @see ../🧪️tests/🖼️cache-images/🟦️.ts */
export async function collectCacheImagesV1(root:string,ports:CacheImagePortsV1,input:Readonly<{dryRun:boolean;signal:AbortSignal;report(line:string):void;environment:NodeJS.ProcessEnv}>):Promise<FleetCollectClassOutcomeV1>{
 const before=ports.volume(),stored=cacheImageStoreRowsV1(await ports.store?.().catch(()=>undefined),Date.now());
 if(before===null)throw Error("the host volume cannot be read / das Hostvolume ist nicht lesbar");
 const missing=cacheImageMissingBytesV1(before),reserve=cacheImageReserveBytesV1(before.totalBytes);
 if(missing===0)return{bytes:0,kept:[{reason:"host-free-enough",count:1,bytes:0}],...stored.length===0?{}:{keptItems:stored}};
 input.report(fleetCollectBothV1("item.cache-images-pressure",{free:formatDiskBytesV1(before.freeBytes),missing:formatDiskBytesV1(missing),reserve:formatDiskBytesV1(reserve)}));
 const oversize=ports.oversize(),items:FleetCollectItemV1[]=oversize.map(row=>({path:row.partition,bytes:row.bytes,reason:"oversize-image"})).sort((first,second)=>second.bytes-first.bytes||(first.path<second.path?-1:1));
 if(input.dryRun)return{bytes:oversize.reduce((sum,row)=>sum+row.bytes,0),items};
 const repo=ports.repo();
 if(repo===undefined)throw Error("no repo binary on this worker / kein repo-Programm auf diesem Worker");
 input.report(fleetCollectBothV1("item.cache-images-inventory",{images:items.map(row=>`${row.path} ${formatDiskBytesV1(row.bytes)}`).join(", ")||"-"}));
 const startedAt=Date.now(),done=await ports.start(repo,I.arguments,{...input.environment,SEMIO_WORKSPACE_ROOT:root,SEMIO_LANGUAGE:"en"},input.signal);
 input.report(done.tail);
 if(done.code!==0)throw Error(`cache collection ended with ${done.code}: ${cacheImageFailureV1(done.tail)}`);
 const after=ports.volume(),gained=after===null?0:Math.max(0,after.freeBytes-before.freeBytes);
 const account=cacheImageAccountV1(done.tail),removed=Object.entries(cacheGcAccountOfV1(done.tail)?.parts??{}),onHost=removed.filter(([part])=>part!=="ledger");
 const holders=oversize.length>0?ports.holders?.(oversize.map(row=>row.partition))??[]:[];
 const remaining=new Map(ports.oversize().map(row=>[row.partition,row.bytes] as const)),retired=oversize.filter(row=>(remaining.get(row.partition)??0)<row.bytes);
 const givenBack=account.given.filter(row=>!retired.some(image=>image.partition===row.partition)),own=retired.reduce((sum,row)=>sum+row.bytes-(remaining.get(row.partition)??0),0)+givenBack.reduce((sum,row)=>sum+row.bytes,0)+onHost.reduce((sum,[,bytes])=>sum+bytes,0);
 input.report(fleetCollectBothV1("item.cache-images-done",{own:formatDiskBytesV1(own),bytes:formatDiskBytesV1(gained)}));
 input.report(fleetCollectBothV1("item.cache-images-evidence",{before:formatDiskBytesV1(before.freeBytes),after:after===null?"?":formatDiskBytesV1(after.freeBytes),retired:retired.map(row=>`${row.partition} ${formatDiskBytesV1(row.bytes)}`).join(", ")||"-",held:String(holders.length)}));
 const heldItems:FleetCollectItemV1[]=holders.filter(row=>row.kind!=="attached"||ports.exists===undefined||!ports.exists(row.detail.split(" (")[0]!)).map(row=>({path:`${row.partition}: ${row.detail}`,bytes:oversize.find(item=>item.partition===row.partition)?.bytes??0,reason:row.kind==="attached"?"retired-image-attached":"retired-image-held"}));
 const stillItems:FleetCollectItemV1[]=oversize.filter(row=>(remaining.get(row.partition)??0)>=row.bytes).map(row=>({path:row.partition,bytes:remaining.get(row.partition)??row.bytes,reason:"oversize-image-remains"}));
 const factItem:FleetCollectItemV1={path:`host free ${before.freeBytes} -> ${after===null?"unreadable":after.freeBytes} bytes; retired ${retired.map(row=>row.partition).join(",")||"-"}; collection exit ${done.code}, ${Date.now()-startedAt} ms, ${done.tail.length} output characters`,bytes:gained,reason:"host-free-measured"};
 const passedItems:FleetCollectItemV1[]=account.passed.slice(0,8).map(row=>({path:row.line,bytes:0,reason:"image-passed-over"}));
 const whys:FleetCollectItemV1[]=done.tail.split("\n").map(line=>line.split(" / ")[0]!.trim()).filter(line=>/^(Oversize image \S+ kept|Image \S+ not refreshed)/.test(line)).slice(0,8).map(line=>({path:line,bytes:0,reason:"retirement-deferred"}));
 const orphans:FleetCollectItemV1[]=done.tail.split("\n").map(line=>line.split(" / ")[0]!.trim()).filter(line=>/^(Detached the orphan image|Orphan image \S+ .*kept|Removed the orphan state root|Orphan state root \S+ kept)/.test(line)).slice(0,24).map(line=>({path:line,bytes:0,reason:line.startsWith("Detached")?"orphan-image-detached":line.startsWith("Removed")?"orphan-state-root-removed":line.startsWith("Orphan state")?"orphan-state-root-kept":"orphan-image-kept"}));
 const spoken:FleetCollectItemV1[]=done.tail.split("\n").map(line=>line.split(" / ")[0]!.trim()).filter(line=>line!==""&&!line.startsWith(CACHE_GC_ACCOUNT_PREFIX_V1.trim())&&!whys.some(row=>row.path===line)&&!orphans.some(row=>row.path===line)&&!passedItems.some(row=>row.path===line)).slice(-6).map(line=>({path:line,bytes:0,reason:"retirement-deferred"}));
 const nothing:FleetCollectItemV1[]=own===0&&removed.length===0&&stillItems.length+passedItems.length+whys.length+heldItems.length+orphans.length===0?[{path:"cache-images",bytes:0,reason:"nothing-due"}]:[];
 const keptItems=[factItem,...stored,...stillItems,...orphans,...passedItems,...nothing,...whys,...spoken,...heldItems],kept:FleetCollectKeptV1[]=[...new Set(keptItems.map(row=>row.reason))].filter(reason=>reason!=="host-free-measured"&&reason!=="retirement-deferred"&&!reason.startsWith("content-store-")).map(reason=>({reason,count:keptItems.filter(row=>row.reason===reason).length,bytes:keptItems.filter(row=>row.reason===reason).reduce((sum,row)=>sum+row.bytes,0)}));
 return{bytes:own,kept,keptItems,items:[...retired.map(row=>({path:row.partition,bytes:row.bytes-(remaining.get(row.partition)??0),reason:"oversize-image"})),...givenBack.map(row=>({path:row.partition,bytes:row.bytes,reason:"image-given-back"})),...removed.map(([part,bytes])=>({path:part,bytes,reason:part==="ledger"?"removed-entries":part==="content-store"?"removed-content-store":"removed-bound"}))]};
}
