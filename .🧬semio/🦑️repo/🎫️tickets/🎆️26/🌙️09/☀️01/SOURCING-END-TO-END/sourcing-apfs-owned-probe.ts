import {mkdirSync,rmSync} from "node:fs";
import {join,resolve} from "node:path";
import {withScriptProcessEnvelope,createScriptProcessEnvelope,createIssuedResourceControlV1} from "@semio-tech/process/routing";
import {captureOwnedCommandV1} from "@semio-tech/process/execution";
const directory=resolve(import.meta.dir,"🗑️generated/apfs-owned-probe"),source=join(directory,"input");
mkdirSync(source,{recursive:true});
try{
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:apfs-owned-probe",maximumElapsedMilliseconds:45000},{},Date.now()),async invocation=>{
  const control=createIssuedResourceControlV1(invocation,"test:apfs-owned-probe",0);
  for(const size of ["63m","128m"]){
   const image=join(directory,size+".dmg");
   try{await captureOwnedCommandV1("/usr/bin/hdiutil",["create","-size",size,"-format","UDRW","-nospotlight","-fs","Case-sensitive APFS","-volname","semio","-srcfolder",source,image],directory,{control});console.log(size+": success");}
   catch(error){console.log(size+": "+String(error));}
  }
 });
}finally{rmSync(directory,{recursive:true,force:true});}
