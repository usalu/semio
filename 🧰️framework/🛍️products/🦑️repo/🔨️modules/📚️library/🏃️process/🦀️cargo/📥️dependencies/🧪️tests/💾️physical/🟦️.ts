import{requireIssuedResourceControlInvocationV1,type ScriptInvocation}from"../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {mkdirSync,writeFileSync,rmSync,lstatSync} from "node:fs";
import {join} from "node:path";
import type {ResourceLeaseControl} from "@semio-tech/process/leases";
import {captureOwnedCommandV1} from "@semio-tech/process/execution";
import {withNativePlatformImageStorageV1} from "@semio-tech/process/artifacts/native-build/storage/platform";
import {acquireNativeStorageV1,nativeStorageRetirementPortV1} from "@semio-tech/process/artifacts/native-build/storage";
import {buildModePolicy} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🎚️mode/🟦️.ts";
import {withRepositoryCargoInputsV1} from "../../🟦️.ts";
import fixture from "../🧫️fixtures/🔣️.json";

/** 🧪️ Qualifies actual offline Cargo acquisition, metadata, compilation and assertion in one fixed original backing. */
export async function proveRepositoryCargoInputsV1(workspace:string,directory:string,invocation:ScriptInvocation,control:ResourceLeaseControl,mode:"prototype"|"release"):Promise<void>{
 requireIssuedResourceControlInvocationV1(control,invocation);return withNativePlatformImageStorageV1({...{directory,filesystemBytes:33554432,maximumPhysicalBytes:41943040,control},leaseDirectory:join(workspace,".cache/b/l/m/data")},async(image,control)=>{const owned=join(image.root,"o"),leaseDirectory=join(workspace,".cache/b/l/m/data");let storage:Awaited<ReturnType<typeof acquireNativeStorageV1>>|undefined;
 try{storage=await acquireNativeStorageV1({policy:{version:1,root:image.root,leaseDirectory,capacityBytes:image.maximumPhysicalBytes,maximumWorkspaceBytes:16777216,maximumArtifactBytes:16777216},control,port:nativeStorageRetirementPortV1(image.port,async()=>rmSync(owned,{recursive:true,force:true})),owner:"original:bounded-inputs:"+mode,kind:"compiler-workspace",bytes:16777216});mkdirSync(owned);const source=join(owned,"s"),home=join(owned,"h"),temporary=join(owned,"tmp"),target=join(owned,"t"),build=join(owned,"b"),captures=join(owned,"c");for(const path of [source,home,temporary])mkdirSync(path);const manifest=join(source,"Cargo.toml");writeFileSync(manifest,fixture.manifestSource);writeFileSync(join(source,"Cargo.lock"),fixture.lockSource);writeFileSync(join(source,"lib.rs"),fixture.librarySource);const environment={...process.env,SEMIO_BUILD_MODE:mode,CARGO_HOME:home,CARGO_TARGET_DIR:target,CARGO_BUILD_BUILD_DIR:build,TMPDIR:temporary,TMP:temporary,TEMP:temporary};
  const heldStorage=storage,metadataArgs=["metadata","--locked","--offline","--format-version=1","--manifest-path",manifest];await withRepositoryCargoInputsV1({invocation,consumption:{kind:"resolution"},workspace,cwd:source,manifest,args:metadataArgs,network:{offline:true},control,storage,environment},async input=>{const metadata=JSON.parse(await captureOwnedCommandV1("cargo",input.selections[0]!.arguments,source,{control:input.control,env:input.environment,output:{maximumBytes:1048576,maximumLines:65536}}));if(metadata.target_directory!==target||metadata.packages.length!==1||metadata.packages[0].name!=="bounded-inputs")throw Error("Actual Cargo bounded dependency/target metadata disagrees");});
  const profile=buildModePolicy(mode).cargoProfile,compile=(args:readonly string[])=>withRepositoryCargoInputsV1({invocation,consumption:{kind:"compiler",producer:"artifact",operation:"test"},workspace,cwd:source,manifest,args,network:{offline:true},control,storage:heldStorage,environment},async input=>{await captureOwnedCommandV1("cargo",input.selections[0]!.arguments,source,{control:input.control,env:input.environment,output:{maximumBytes:1048576,maximumLines:65536}});});
  await compile(["test","--no-run","--locked","--offline","--profile",profile,"--manifest-path",manifest,"-p","bounded-inputs","--lib"]);
  await compile(["test","--locked","--offline","--profile",profile,"--manifest-path",manifest,"-p","bounded-inputs","--lib","--","--nocapture","--test-threads=1"]);
  await storage.recheck();
 }finally{await storage?.retire();}
});}
