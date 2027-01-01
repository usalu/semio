/** 🧲️ The attached disk images of the rebuildable partitions themselves: an image that stays attached after its volume was unmounted (`umount` leaves it attached and its helper alive) reads like somebody's use, so the collector kept such a partition for ever although no process held a file inside. The images of the partitions a collection is about to take are detached first, never with force.
 * @see ./🧪️vectors.json
 * @see ./🐍️.py
 * @see ../🟦️.ts
 * @see ../../../../../../../../🔨️modules/🏃️process/💿️image-detach/🟦️.ts */
import{join,sep}from"node:path";
import{detachDiskImageV1,imageDetachRefusalTextV1,listDiskImagesV1,type ImageDetachPortsV1,type ImageRowV1}from"../../../../../../../../🔨️modules/🏃️process/💿️image-detach/🟦️.ts";
import{emergencyHoldersV1,emergencyLeaseLiveV1,emergencyLeasesV1}from"../../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🚨️emergency/🟨️.mjs";
import type{EmergencyPolicyV1,EmergencyPortsV1}from"../../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🚨️emergency/🟨️.d.mts";
import texts from"./📖️texts.json"with{type:"json"};

/** 📋️ One partition or tree a collection would take, in the order it takes them. */
export type PlannedRemovalV1=Readonly<{id:string;bytes:number}>;
/** 📣️ What happened to one image: `reason` is absent when it was detached. */
export type OwnImageOutcomeV1=Readonly<{partition:string;image:string;detached:boolean;reason?:string}>;

const below=(path:string,root:string):boolean=>path===root||path.startsWith(root.endsWith(sep)?root:root+sep);
const first=(devices:readonly string[]):string|undefined=>[...devices].sort((left,right)=>left.length-right.length||(left<right?-1:1))[0];
const fill=(text:string,values:Readonly<Record<string,string>>):string=>text.replace(/<([a-z]+)>/gu,(whole,name:string)=>values[name]??whole);

/** 📣️ The bilingual line (`English / Deutsch`) of one outcome. */
export const ownImageLineV1=(row:OwnImageOutcomeV1):string=>row.detached?[texts.detached.en,texts.detached.de].map(text=>fill(text,row as unknown as Record<string,string>)).join(" / "):[texts.kept.en,texts.kept.de].map(text=>fill(text,{partition:row.partition,image:row.image,reason:row.reason??""})).join(" / ");

/** 🧲️ Detaches the images at or below the partitions of `planned`, in its order, until the bytes they free reach `targetBytes`: what the collection would not take keeps its image. A partition that a live process holds (a working directory inside counts, the image helpers of `releaseCommands` do not) or a live lease covers keeps it too. The listing is read anew right before each detach and the device must still belong to exactly this image. Whatever cannot be read leaves everything attached. */
export function detachOwnImagesV1(input:Readonly<{root:string;policy:EmergencyPolicyV1;ports:EmergencyPortsV1;images:ImageDetachPortsV1;planned:readonly PlannedRemovalV1[];freeBytes:number;targetBytes:number;nowMs:number;deadlineMs:number;signal?:AbortSignal;clock?():number}>):readonly OwnImageOutcomeV1[]{
 const{root,policy,ports,images,planned,targetBytes,clock=Date.now}=input,done:OwnImageOutcomeV1[]=[];
 let projected=input.freeBytes;
 const stopped=()=>input.signal?.aborted===true||clock()>=input.deadlineMs;
 for(const step of planned){
  if(projected>=targetBytes||stopped())break;
  const partition=policy.partitions.find(row=>row.id===step.id);
  if(partition===undefined){projected+=step.bytes;continue;}
  const listed:readonly ImageRowV1[]|undefined=images.list===undefined?listDiskImagesV1(images):images.list();
  if(listed===undefined)break;
  const path=join(root,policy.nativeRoot,...partition.directory),names=[...new Set([path,ports.realpath(path)])],own=listed.filter(row=>names.some(name=>below(row.image,name)));
  if(own.length===0){projected+=step.bytes;continue;}
  ports.fresh();
  const open=ports.open(),leases=emergencyLeasesV1(root,policy,ports,input.nowMs);
  if(open===null||leases===null)break;
  if(emergencyHoldersV1(open.filter(row=>row.fd==="cwd"||!policy.releaseCommands.includes(row.command)),names,ports.self,true).length>0||emergencyLeaseLiveV1(names,policy.leaseResourcePrefix,leases.held,leases.queued))continue;
  let whole=true;
  for(const row of own){
   if(stopped()){whole=false;break;}
   const device=first(row.devices),result=detachDiskImageV1({image:row.image,device,deviceAttachedByCaller:true,force:"never"},images);
   done.push({partition:step.id,image:row.image,detached:result.detached,...result.detached?{}:{reason:imageDetachRefusalTextV1(result.reason??"failed",{image:row.image,device})}});
   if(!result.detached){whole=false;break;}
  }
  if(whole)projected+=step.bytes;
 }
 ports.fresh();
 return done;
}
