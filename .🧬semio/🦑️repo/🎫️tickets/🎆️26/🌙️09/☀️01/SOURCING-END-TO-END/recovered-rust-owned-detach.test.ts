import{test,expect}from"bun:test";
import{lstatSync,readFileSync,readdirSync,rmdirSync}from"node:fs";
import{join,resolve}from"node:path";
import{declareBuildTestEnvelopeV1,withBuildTestInvocationV1}from"../../../../../../../🧰️framework/🔨️modules/🏃️process/🧪️testing/📥️invocation/🟦️.ts";
import{withIssuedResourceControlV1}from"../../../../../../../🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import{captureOwnedCommandV1}from"../../../../../../../🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/🟦️.ts";
import{nativeImageInformationV1}from"../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/📥️information/🟦️.ts";
import{detachDiskImageAsyncV1,imageRunOfThrowingV1,requireImageDetachedV1}from"../../../../../../../🧰️framework/🔨️modules/🏃️process/💿️image-detach/🟦️.ts";

declareBuildTestEnvelopeV1({owner:"test:recovered-rust-owned-detach",maximumElapsedMilliseconds:120000,capabilities:{}});
test("detach only the verified retained read-only staged image",()=>withBuildTestInvocationV1(original=>withIssuedResourceControlV1(original,"test:recovered-rust-owned-detach",100000,async control=>{
 const generated=resolve(import.meta.dir,"🗑️generated"),base=join(generated,"readonly-PzQjAw"),mount=join(base,"m"),image=join(generated,"recovered-rust-dec17.img"),proof=JSON.parse(readFileSync(join(generated,"recovered-rust-dec17.proof.json"),"utf8"));
 const guard=()=>{const b=lstatSync(base,{bigint:true}),s=lstatSync(image,{bigint:true});if(!b.isDirectory()||b.isSymbolicLink()||b.dev!==16777233n||b.ino!==398316452n||!s.isFile()||s.isSymbolicLink()||s.nlink!==1n||s.dev!==16777233n||s.ino!==398308792n||String(s.mtimeNs)!==proof.fileMtimeNs||String(s.size)!==String(proof.size))throw Error("Exact original scratch and staged file required");};
 const capture=(program:string,args:readonly string[])=>captureOwnedCommandV1(program,args,base,{control,output:{maximumBytes:1048576,maximumLines:8192}});
 const roster=async()=>{const x=nativeImageInformationV1(await capture("/usr/bin/hdiutil",["info","-plist"]));return(Array.isArray(x.images)?x.images:[]).filter((row:any)=>row?.["image-path"]===image);};
 guard();const rows=await roster(),entities=(rows[0] as any)?.["system-entities"]??[],whole=entities.filter((row:any)=>row["content-hint"]==="GUID_partition_scheme"&&row["dev-entry"]==="/dev/disk6"),mounted=entities.filter((row:any)=>row["dev-entry"]==="/dev/disk7s1"&&row["mount-point"]===mount);if(rows.length!==1||whole.length!==1||mounted.length!==1)throw Error("Exact owned staged image association required");
 const request={image,device:"/dev/disk6",deviceAttachedByCaller:true,force:"never"} as const;requireImageDetachedV1(await detachDiskImageAsyncV1(request,{run:imageRunOfThrowingV1((program,args)=>capture(program,args))}),request);expect((await roster()).length).toBe(0);guard();if(JSON.stringify(readdirSync(base))!==JSON.stringify(["m"])||readdirSync(mount).length)throw Error("Empty owned scratch mount required");rmdirSync(mount);rmdirSync(base);console.log(JSON.stringify({detached:true,imageInode:proof.fileIno,size:proof.size,mtimeNs:proof.fileMtimeNs}));
})),120000);
