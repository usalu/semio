import{test}from"bun:test";
import{readFileSync,existsSync}from"node:fs";
import{join,resolve}from"node:path";
import{declareBuildTestEnvelopeV1,withBuildTestInvocationV1}from"../../../../../../../🧰️framework/🔨️modules/🏃️process/🧪️testing/📥️invocation/🟦️.ts";
import{createIssuedResourceControlV1}from"../../../../../../../🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import{openExistingNativePlatformImageV1}from"../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts";
declareBuildTestEnvelopeV1({owner:"test:hub-existing-storage-probe",maximumElapsedMilliseconds:45000,capabilities:{artifacts:true}});
test("opens only already mounted lease then dependencies backing",()=>withBuildTestInvocationV1(async original=>{
 const root=resolve(import.meta.dir,"../../../../../../.."),leases=join(root,".cache/b/l"),leaseDirectory=join(leases,"m/data"),control=createIssuedResourceControlV1(original,"cache:existing-probe",30000);
 if(!existsSync(leaseDirectory))throw Error("Existing lease directory required");
 for(const name of ["l","d"]){const directory=join(root,".cache/b",name),receipt=JSON.parse(readFileSync(join(directory,"image.json"),"utf8"));console.log("probe-start",name);const image=await openExistingNativePlatformImageV1({directory,leaseDirectory,filesystemBytes:receipt.filesystemBytes,maximumPhysicalBytes:receipt.maximumPhysicalBytes,control},"mounted");try{await image.recheck(control);console.log("probe-ok",name);}finally{await image.close();}}
}));
