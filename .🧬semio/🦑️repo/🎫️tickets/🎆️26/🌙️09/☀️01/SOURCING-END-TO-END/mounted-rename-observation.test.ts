import {test,expect} from "bun:test";
import {mkdtempSync,mkdirSync,renameSync,rmSync,existsSync,lstatSync} from "node:fs";
import {join,resolve} from "node:path";
import {declareBuildTestEnvelopeV1,withBuildTestInvocationV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🧪️testing/📥️invocation/🟦️.ts";
import {withIssuedResourceControlV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import {captureOwnedCommandV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/🟦️.ts";
import {nativeImageInformationV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/📥️information/🟦️.ts";
import {detachDiskImageAsyncV1,imageRunOfThrowingV1,requireImageDetachedV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/💿️image-detach/🟦️.ts";

declareBuildTestEnvelopeV1({owner:"test:mounted-rename-observation",maximumElapsedMilliseconds:120000,capabilities:{}});
test("a private mounted image follows and reverses its enclosing directory rename",()=>withBuildTestInvocationV1(original=>withIssuedResourceControlV1(original,"test:mounted-rename-observation",100000,async control=>{
 const generated=resolve(import.meta.dir,"🗑️generated"),base=mkdtempSync(join(generated,"mount-observe-")),canonical=join(base,"r"),retained=join(base,"birth"),mount=join(canonical,"m"),image=join(canonical,"probe.sparseimage");
 if(image.length>256)throw Error("Bounded ticket image path required");mkdirSync(canonical);mkdirSync(mount);
 const baseStat=lstatSync(base),folderStat=lstatSync(canonical),guard=()=>{const row=lstatSync(base);if(!row.isDirectory()||row.isSymbolicLink()||row.dev!==baseStat.dev||row.ino!==baseStat.ino)throw Error("Exact private test directory required");};
 const move=(from:string,to:string)=>{guard();const row=lstatSync(from);if(!row.isDirectory()||row.isSymbolicLink()||row.dev!==folderStat.dev||row.ino!==folderStat.ino||existsSync(to))throw Error("Exact private envelope required");renameSync(from,to);guard();};
 const capture=(program:string,args:readonly string[])=>captureOwnedCommandV1(program,args,base,{control,output:{maximumBytes:1048576,maximumLines:8192}});
 const roster=async()=>{const info=nativeImageInformationV1(await capture("/usr/bin/hdiutil",["info","-plist"]));return(Array.isArray(info.images)?info.images:[]).filter((row:any)=>row?.["image-path"]===image);};
 let attachAttempted=false,detached=false,primary:unknown;
 try{
  await capture("/usr/bin/hdiutil",["create","-size","128m","-fs","Case-sensitive APFS","-type","SPARSE","-volname","semio-observe","-quiet",image]);
  attachAttempted=true;await capture("/usr/bin/hdiutil",["attach","-nobrowse","-mountpoint",mount,"-plist",image]);
  const locate=async(expected:string)=>{for(let turn=0;turn<10;turn++){const rows=await roster(),entities=(rows[0] as any)?.["system-entities"]??[],found=entities.filter((row:any)=>row["mount-point"]===expected);if(rows.length===1&&found.length===1)return {image:(rows[0] as any)["image-path"],mount:expected,device:found[0]["dev-entry"]};await new Promise(done=>setTimeout(done,200));}throw Error("Expected single mounted association unavailable: "+expected);};
  const before=await locate(mount);move(canonical,retained);const moved=await locate(join(retained,"m"));move(retained,canonical);const reversed=await locate(mount);
  console.log(JSON.stringify({before,moved,reversed}));expect(moved.image).toBe(image);expect(reversed.image).toBe(image);expect(moved.device).toBe(before.device);expect(reversed.device).toBe(before.device);
 }catch(error){primary=error;}
 finally{
  try{
   guard();if(existsSync(retained)&&!existsSync(canonical))move(retained,canonical);
   if(attachAttempted){const rows=await roster();if(rows.length!==1)throw Error("Exact private image association required for cleanup");const entities=(rows[0] as any)["system-entities"]??[],device=entities.map((row:any)=>row["dev-entry"]).find((v:unknown)=>typeof v==="string"&&/^\/dev\/disk[0-9]+$/u.test(v));if(!device)throw Error("Exact private image device required for cleanup");const request={image,device,deviceAttachedByCaller:true,force:"never"} as const;requireImageDetachedV1(await detachDiskImageAsyncV1(request,{run:imageRunOfThrowingV1((program,args)=>capture(program,args))}),request);detached=true;}
   guard();if(!attachAttempted||detached)rmSync(base,{recursive:true});
  }catch(cleanup){if(primary)throw new AggregateError([primary,cleanup],"Private image cleanup retained");throw cleanup;}
 }
 if(primary)throw primary;
})),120000);
