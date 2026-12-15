import{detachTestMountV1}from"../../../../../💿️image-detach/🧪️tests/🧰️helper/🟦️.ts";
import{expect,test}from"bun:test";
import{createHash}from"node:crypto";
import{spawnSync}from"node:child_process";
import{lstatSync,existsSync,mkdtempSync,mkdirSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{join}from"node:path";
import{realpathSync}from"node:fs";
import{createIssuedResourceControlV1}from"../../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import{declareBuildTestEnvelopeV1,withBuildTestInvocationV1}from"../../../../../🧪️testing/📥️invocation/🟦️.ts";
import{openNativePlatformStorageV1}from"../../../../../📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts";
import{withNativeImageMetadataV1}from"../../../../../📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🧾️metadata/🟦️.ts";
import{hermeticScratchRootV1}from"../../../../../🧪️testing/🧰️toolchain/🧼️hermetic/🟦️.ts";
import{retirePersistentStateTransferMarkersV1}from"../🟦️.ts";
import fixture from"./🔣️.json" with{type:"json"};
declareBuildTestEnvelopeV1({owner:"test:state-marker-retirement",maximumElapsedMilliseconds:180000,capabilities:{}});
const digest=(bytes:string)=>createHash("sha256").update(bytes).digest("hex");
test.skipIf(process.platform!=="darwin")("exact markers survive interruption and reject foreign or pending data",()=>withBuildTestInvocationV1(async invocation=>{
 const scratch=realpathSync(mkdtempSync(join(hermeticScratchRootV1("markers"),"mr-"))),leaseDirectory=join(scratch,"l");mkdirSync(leaseDirectory);const control=createIssuedResourceControlV1(invocation,"test:marker-retirement",160000),image=await openNativePlatformStorageV1({directory:join(scratch,"i"),leaseDirectory,filesystemBytes:1536*1024*1024,maximumPhysicalBytes:1537*1024*1024,control});
 try{await withNativeImageMetadataV1(image,control,async(metadata,actual)=>{const records=fixture.records.map(row=>({path:join(image.root,row.name),sha256:digest(row.text)}));for(let i=0;i<records.length;i++)writeFileSync(records[i]!.path,fixture.records[i]!.text);const first=records[0]!,second=records[1]!;const oracle=spawnSync("repo",["tools","exec","--light","python","--","-c","import hashlib,sys; print(*[hashlib.sha256(open(p,\"rb\").read()).hexdigest() for p in sys.argv[1:]],sep=\"\\n\")",first.path,second.path],{encoding:"utf8"});expect(oracle.status,oracle.stderr).toBe(0);expect(oracle.stdout.trim().split("\n")).toEqual(records.map(row=>row.sha256));let interrupted=false;const check=()=>{if(!interrupted&&!existsSync(first.path)&&existsSync(second.path)){interrupted=true;throw Error("injected interruption");}};await expect(retirePersistentStateTransferMarkersV1(records,actual,metadata,check)).rejects.toThrow("injected interruption");expect(existsSync(first.path)).toBe(false);expect(existsSync(second.path)).toBe(true);await retirePersistentStateTransferMarkersV1(records,actual,metadata,()=>{});expect(existsSync(second.path)).toBe(false);await retirePersistentStateTransferMarkersV1(records,actual,metadata,()=>{});
 writeFileSync(first.path,fixture.foreign);writeFileSync(second.path,fixture.records[1]!.text);await expect(retirePersistentStateTransferMarkersV1(records,actual,metadata,()=>{})).rejects.toThrow("Foreign State marker retained");expect(readFileSync(first.path,"utf8")).toBe(fixture.foreign);expect(existsSync(second.path)).toBe(true);writeFileSync(first.path,fixture.records[0]!.text);writeFileSync(first.path+".new",fixture.foreign);await expect(retirePersistentStateTransferMarkersV1(records,actual,metadata,()=>{})).rejects.toThrow("Unknown pending State marker retained");expect(existsSync(first.path)).toBe(true);expect(existsSync(second.path)).toBe(true);await expect(retirePersistentStateTransferMarkersV1([{path:first.path,sha256:null}],actual,metadata,()=>{})).rejects.toThrow("Foreign State marker retained");});}finally{await image.close();if(existsSync(image.root)&&existsSync(image.image)&&lstatSync(image.root).dev!==lstatSync(image.image).dev){const result=detachTestMountV1(image.root);expect(result.status,result.stderr).toBe(0);}rmSync(scratch,{recursive:true,force:true});}
}),170000);
