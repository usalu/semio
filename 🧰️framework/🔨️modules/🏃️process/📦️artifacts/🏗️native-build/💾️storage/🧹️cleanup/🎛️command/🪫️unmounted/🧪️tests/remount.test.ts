import{detachTestMountV1}from"../../../../../../../💿️image-detach/🧪️tests/🧰️helper/🟦️.ts";
import{hermeticScratchRootV1}from"../../../../../../../🧪️testing/🧰️toolchain/🧼️hermetic/🟦️.ts";
import{expect,test}from"bun:test";
import{existsSync,lstatSync,mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync}from"node:fs";
import{join}from"node:path";
import{declareBuildTestEnvelopeV1,withBuildTestInvocationV1}from"../../../../../../../🧪️testing/📥️invocation/🟦️.ts";
import{createIssuedResourceControlV1}from"../../../../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import{openExistingNativePlatformImageV1,openNativePlatformStorageV1,openRemountedExistingNativePlatformImageV1}from"../../../../🌐️platform/🟦️.ts";

declareBuildTestEnvelopeV1({owner:"test:existing-native-remount",maximumElapsedMilliseconds:180000,capabilities:{artifacts:true}});

test.skipIf(process.platform!=="darwin")("a verified inactive image is remounted by the single remounting open without a refusal, stays mounted and is then observed by the strict open",()=>withBuildTestInvocationV1(async original=>{
 const scratch=realpathSync(mkdtempSync(join(hermeticScratchRootV1("native-build")!,"rm-"))),directory=join(scratch,"i"),leaseDirectory=join(scratch,"l"),root=join(directory,"m"),file=join(directory,"fixed.dmg");
 mkdirSync(leaseDirectory);
 const options=(name:string)=>({directory,leaseDirectory,filesystemBytes:33554432,maximumPhysicalBytes:34603008,control:createIssuedResourceControlV1(original,"cache:"+name,120000)});
 const mounted=()=>lstatSync(root).dev!==lstatSync(file).dev,detach=()=>detachTestMountV1(root);
 try{
  const born=await openNativePlatformStorageV1(options("remount-born"));
  try{writeFileSync(join(root,"owned"),"witness");}finally{await born.close();}
  expect(mounted()).toBe(true);
  expect(detach().status).toBe(0);expect(mounted()).toBe(false);
  const remounted=await openRemountedExistingNativePlatformImageV1(options("remount-open"));
  try{expect(mounted()).toBe(true);}finally{await remounted.close();}
  expect(mounted()).toBe(true);
  const strict=await openExistingNativePlatformImageV1(options("remount-observe"),"mounted");
  try{expect(mounted()).toBe(true);}finally{await strict.close();}
  const again=await openRemountedExistingNativePlatformImageV1(options("remount-mounted"));await again.close();
  expect(mounted()).toBe(true);
 }finally{
  if(existsSync(root)&&existsSync(file)&&lstatSync(root).dev!==lstatSync(file).dev)expect(detach().status).toBe(0);
  rmSync(scratch,{recursive:true,force:true});
 }
}),150000);
