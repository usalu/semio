import{existsSync}from"node:fs";
import{basename,dirname,join}from"node:path";
import{spawn}from"node:child_process";
import{detachDiskImageAsyncV1,isProtectedDiskImageV1}from"../../../../../../../🔨️modules/🏃️process/💿️image-detach/🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

export const ORPHAN_IMAGE_POLICY_V1=schema.policy;
const P=ORPHAN_IMAGE_POLICY_V1;

/** 🧟️ One attached image of the host: its image path, its whole disk (the first `/dev/diskN` of its entities, detaching it detaches the volumes with it) and the mount points of its volumes. */
export type OrphanImageAttachV1=Readonly<{image:string;device:string|undefined;mounts:readonly string[]}>;
export type OrphanImageReasonV1="out-of-scope"|"image-live"|"holders-unknown"|"held"|"no-device"|"limit";
export type OrphanImageVerdictV1=Readonly<{action:"detach"|"keep";reason:OrphanImageReasonV1|"file-gone"}>;

/** 🧟️ The attached images of `hdiutil info -plist` with their whole disk and mount points. Pure.
 * @see ./🧪️tests/🟦️.ts */
export function orphanImageAttachedV1(text:string):readonly OrphanImageAttachV1[]{
 const unescape=(value:string)=>value.replace(/&lt;/gu,"<").replace(/&gt;/gu,">").replace(/&quot;/gu,"\"").replace(/&apos;/gu,"'").replace(/&amp;/gu,"&");
 return text.split("<key>image-path</key>").slice(1).map((block):OrphanImageAttachV1|undefined=>{
  const path=/^\s*<string>([^<]*)<\/string>/u.exec(block)?.[1];
  if(path===undefined)return undefined;
  return{image:unescape(path),device:/<key>dev-entry<\/key>\s*<string>(\/dev\/disk\d+)<\/string>/u.exec(block)?.[1],mounts:[...block.matchAll(/<key>mount-point<\/key>\s*<string>([^<]*)<\/string>/gu)].map(row=>unescape(row[1]!))};
 }).filter((row):row is OrphanImageAttachV1=>row!==undefined);
}

/** 🧟️ The decision table, first matching row wins: an image outside the checkout's cache directory stays, one whose file exists is live and stays, one without a device cannot be detached, unreadable holders keep it, a process that holds a file of its volume keeps it, otherwise it is detached because its file is gone. Pure.
 * @see ./🧪️tests/🟦️.ts */
export function orphanImageVerdictV1(facts:Readonly<{inScope:boolean;exists:boolean;device:boolean;holders:number|null}>):OrphanImageVerdictV1{
 const keep=(reason:OrphanImageReasonV1):OrphanImageVerdictV1=>({action:"keep",reason});
 if(!facts.inScope)return keep("out-of-scope");
 if(facts.exists)return keep("image-live");
 if(!facts.device)return keep("no-device");
 if(facts.holders===null)return keep("holders-unknown");
 if(facts.holders>0)return keep("held");
 return{action:"detach",reason:"file-gone"};
}

export type OrphanImagePortsV1=Readonly<{
 attached():Promise<readonly OrphanImageAttachV1[]|null>;
 exists(path:string):boolean;
 holders(mounts:readonly string[]):Promise<number|null>;
 detach(device:string,force:boolean,image:string):Promise<boolean>;
}>;
export type OrphanImageRowV1=Readonly<{image:string;device:string|undefined;result:"detached"|"forced"|"failed"|"kept";reason:string}>;

/** 🧟️ Detaches every attached image of the checkout whose file is gone and that no process holds, politely first, by force when the polite detach failed and no holder appeared meanwhile; a dry run only names them. At most `maximumImages` per sweep. An unreadable attach table answers nothing.
 * @see ./🧪️tests/🟦️.ts */
export async function sweepOrphanImagesV1(root:string,ports:OrphanImagePortsV1,options:Readonly<{dryRun:boolean;signal?:AbortSignal}>):Promise<readonly OrphanImageRowV1[]>{
 const table=await ports.attached();if(table===null)return[];
 const scope=join(root,P.scopeDirectory)+"/",rows:OrphanImageRowV1[]=[];let taken=0;
 const live=(row:OrphanImageAttachV1)=>ports.exists(row.image)||row.mounts.some(mount=>{const birth=dirname(mount);return basename(mount)==="m"&&dirname(birth)===scope.slice(0,-1)&&/^birth-[0-9a-f]{24}$/u.test(basename(birth))&&ports.exists(join(birth,"fixed.dmg"));});
 for(const row of table){
  options.signal?.throwIfAborted();
  const inScope=row.image.startsWith(scope)&&!isProtectedDiskImageV1(row.image);if(!inScope)continue;
  const exists=live(row),holders=exists||row.device===undefined?0:await ports.holders(row.mounts),verdict=orphanImageVerdictV1({inScope,exists,device:row.device!==undefined,holders});
  if(verdict.action==="keep"){if(verdict.reason!=="image-live")rows.push({image:row.image,device:row.device,result:"kept",reason:verdict.reason});continue;}
  if(taken>=P.maximumImages){rows.push({image:row.image,device:row.device,result:"kept",reason:"limit"});continue;}
  taken++;
  if(options.dryRun){rows.push({image:row.image,device:row.device,result:"kept",reason:"dry-run"});continue;}
  if(live(row)){rows.push({image:row.image,device:row.device,result:"kept",reason:"image-live"});continue;}
  if(await ports.detach(row.device!,false,row.image)){rows.push({image:row.image,device:row.device,result:"detached",reason:"polite"});continue;}
  const again=await ports.holders(row.mounts);
  if(again!==0){rows.push({image:row.image,device:row.device,result:"kept",reason:again===null?"holders-unknown":"held"});continue;}
  if(live(row)){rows.push({image:row.image,device:row.device,result:"kept",reason:"image-live"});continue;}
  rows.push(await ports.detach(row.device!,true,row.image)?{image:row.image,device:row.device,result:"forced",reason:"force"}:{image:row.image,device:row.device,result:"failed",reason:"detach-failed"});
 }
 return Object.freeze(rows);
}

const run=(program:string,args:readonly string[],timeoutMs:number,signal?:AbortSignal):Promise<Readonly<{code:number|null;stdout:string}>>=>new Promise(done=>{
 let stdout="";
 try{
  const child=spawn(program,[...args],{stdio:["ignore","pipe","ignore"],windowsHide:true,timeout:timeoutMs,killSignal:"SIGKILL",...signal===undefined?{}:{signal}});
  child.stdout.on("data",chunk=>{stdout=(stdout+String(chunk)).slice(-4194304);});
  child.on("error",()=>done({code:null,stdout}));
  child.on("close",code=>done({code,stdout}));
 }catch{done({code:null,stdout});}
});

/** 🧟️ The machine as the sweep asks it (a detach re-reads the table right before and goes ahead only while the device is still listed with the same image path, so a device number another image took over meanwhile is never detached): macOS only (`hdiutil info -plist`, `hdiutil detach`, `hdiutil detach -force`, each bounded; never `diskutil`), the holders of a volume by `lsof` with the disk image helper left out. */
export function realOrphanImagePortsV1(signal?:AbortSignal):OrphanImagePortsV1{
 return Object.freeze({
  attached:async()=>{if(process.platform!=="darwin")return null;const out=await run("hdiutil",["info","-plist"],P.holderMilliseconds,signal);return out.code===0?orphanImageAttachedV1(out.stdout):null;},
  exists:path=>existsSync(path),
  holders:async mounts=>{
   if(mounts.length===0)return 0;
   let count=0;
   for(const mount of mounts){const out=await run("lsof",["-nP","-Fc","--",mount],P.holderMilliseconds,signal);if(out.code!==0&&out.code!==1)return null;count+=out.stdout.split("\n").filter(line=>line.startsWith("c")&&!/^c(diskimages-helper|hdiejectd|fseventsd|mds|mds_stores)/u.test(line)).length;}
   return count;
  },
  detach:async(device,force,image)=>{
   const ports={run:async(program:string,args:readonly string[])=>{const out=await run(program.split("/").pop()!,args,args[0]==="info"?P.holderMilliseconds:force?P.forceMilliseconds:P.politeMilliseconds,signal);return{status:out.code,stdout:out.stdout};}};
   return(await detachDiskImageAsyncV1({image,device,deviceAttachedByCaller:true,force:force?"direct":"never"},ports)).detached;
  },
 });
}
