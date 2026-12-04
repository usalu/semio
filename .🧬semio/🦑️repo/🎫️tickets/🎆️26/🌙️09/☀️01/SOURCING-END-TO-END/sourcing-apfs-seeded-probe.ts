import {mkdirSync,rmSync} from "node:fs";
import {join,resolve} from "node:path";
import {withScriptProcessEnvelope,createScriptProcessEnvelope,createIssuedResourceControlV1} from "@semio-tech/process/routing";
import {captureOwnedCommandV1} from "@semio-tech/process/execution";
const directory=resolve(import.meta.dir,"🗑️generated/apfs-seeded-probe");mkdirSync(directory,{recursive:true});
const old=process.env.TMPDIR;process.env.TMPDIR=directory;
try{
 const {createNativeImageVolumeSilenceSeedV1,nativeImageSeededCreateArgumentsV1}=await import(resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🤫️silence/🟦️.ts"));
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:apfs-seeded-probe",maximumElapsedMilliseconds:45000},{},Date.now()),async invocation=>{
  const control=createIssuedResourceControlV1(invocation,"test:apfs-seeded-probe",0);
  for(const size of [63,128]){
   const seed=createNativeImageVolumeSilenceSeedV1(),image=join(directory,size+".dmg"),args=nativeImageSeededCreateArgumentsV1(size*1024*1024,image,seed.directory);
   try{await captureOwnedCommandV1("/usr/bin/hdiutil",[...args],directory,{control,output:{maximumBytes:65536,maximumLines:512}});console.log(size+"m declared / "+args[2]+" initial: success");}
   catch(error){console.log(size+"m declared / "+args[2]+" initial: "+String(error));}
   finally{seed.dispose();}
  }
 });
}finally{if(old===undefined)delete process.env.TMPDIR;else process.env.TMPDIR=old;rmSync(directory,{recursive:true,force:true});}
