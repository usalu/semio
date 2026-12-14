import {posix} from "node:path";
import type {NativeImageShardLayoutV1} from "../🟦️.ts";

type MountV1=Readonly<{source:string;mountPoint:string}>;
type AttachedV1=Readonly<{layout:NativeImageShardLayoutV1;device:string}>;
const fail=():never=>{throw Error("Incomplete or conflicting nested image mount inventory");};
const below=(root:string,path:string)=>path.startsWith(root+"/");
const absolute=(path:string)=>path.startsWith("/")&&posix.normalize(path)===path&&!path.includes("\0");

/** 📋️ Parses the complete Darwin mount listing, refusing ambiguous or malformed records. */
export function parseNativeImageMountTableV1(text:string):readonly MountV1[]{
 if(!text.endsWith("\n")||text.includes("\0"))return fail();
 return text.slice(0,-1).split("\n").map(line=>{
  const found=/^(.+?) on (.+) \(([^()]*)\)$/u.exec(line);
  if(!found||found[1]!.includes(" on ")||found[2]!.includes(" on ")||!absolute(found[2]!))return fail();
  return {source:found[1]!,mountPoint:found[2]!};
 });
}

/** 📡️ Captures the kernel mount table using the caller's bounded, controlled command runner. */
export function readNativeImageMountTableV1(run:(program:string,args:readonly string[])=>Promise<string>):Promise<string>{return run("/sbin/mount",[]);}

/** 🔎️ Correlates a locked, strictly validated shard ledger with both system inventories. */
export function inventoryNativeImageShardMountsV1(input:Readonly<{parent:NativeImageShardLayoutV1;layouts:readonly NativeImageShardLayoutV1[];information:Record<string,unknown>;mountTable:string}>):Readonly<{parent:AttachedV1;children:readonly AttachedV1[]}>{
 const layouts=[input.parent,...input.layouts],root=input.parent.mountPoint,rows=input.information.images;
 if(!absolute(root)||!Array.isArray(rows)||rows.length>1024)return fail();
 for(const field of ["image","mountPoint","leaseResource"] as const){const values=layouts.map(layout=>layout[field]);if(values.some(value=>typeof value!=="string"||!value)||new Set(values).size!==values.length)return fail();}
 if(layouts.some(layout=>!absolute(layout.image)||!absolute(layout.mountPoint))||input.layouts.some(layout=>!below(root,layout.mountPoint)))return fail();
 const mounts=parseNativeImageMountTableV1(input.mountTable).filter(row=>row.mountPoint===root||below(root,row.mountPoint));
 if(new Set(mounts.map(row=>row.mountPoint)).size!==mounts.length)return fail();
 const result:AttachedV1[]=[];
 for(const layout of layouts){
  const matched=rows.filter(row=>row&&typeof row==="object"&&row["image-path"]===layout.image);
  const mount=mounts.filter(row=>row.mountPoint===layout.mountPoint);
  if(matched.length>1||mount.length>1)return fail();
  if(matched.length===0&&mount.length===0){if(layout===input.parent)return fail();continue;}
  if(matched.length!==1||mount.length!==1)return fail();
  const entities=matched[0]["system-entities"];
  if(!Array.isArray(entities)||!entities.length||!/^\/dev\/disk[0-9]+$/u.test(entities[0]?.["dev-entry"]))return fail();
  const mounted=entities.filter(entity=>entity&&typeof entity==="object"&&entity["mount-point"]!==undefined);
  if(mounted.length!==1||mounted[0]["mount-point"]!==layout.mountPoint||mounted[0]["dev-entry"]!==mount[0]!.source)return fail();
  result.push({layout,device:entities[0]["dev-entry"]});
 }
 if(result.length!==mounts.length||new Set(result.map(row=>row.device)).size!==result.length)return fail();
 for(const row of rows){
  if(!row||typeof row!=="object"||!Array.isArray(row["system-entities"]))return fail();
  for(const entity of row["system-entities"]){
   const point=entity?.["mount-point"];
   if(typeof point==="string"&&(point===root||below(root,point))&&!result.some(found=>found.layout.image===row["image-path"]&&found.layout.mountPoint===point))return fail();
   if(result.some(found=>found.device===entity?.["dev-entry"]&&found.layout.image!==row["image-path"]))return fail();
  }
 }
 return {parent:result[0]!,children:result.slice(1)};
}
