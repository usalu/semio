import {join} from "node:path";
import {existsSync,realpathSync} from "node:fs";
import {readPhysicalFileV1,observePhysicalFileV1} from "@semio-tech/framework-filesystem/observation";
import {acquireResourceLease,captureResourceLeaseWriterProofV1,checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {requireIssuedResourceControlInvocationV1,scriptInvocationEnvironment,type ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {compilerStateResourceV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🗃️state/🟦️.ts";
import {readNativeStorageReservationPolicyV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
import {requireNativeStoragePathV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {pythonEnvironmentV1,pythonInterpreterV1,pythonProjectV1,pythonSeriesV1,toolchainHostV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🧰️toolchains/🟦️.ts";
import {nativeCallerPhaseV1,readNativeCallerAuthorityV1,sameCallerCheckoutV1} from "../../../📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {withRepositoryToolingStoreV1} from "../../../💾️storage/🔒️enforcement/🛠️tools/🟦️.ts";
import {withExistingRepositoryCacheStoreV1,withRepositoryCacheStoreV1} from "../../../💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts";
import {pinnedUvEnvironmentV1,provisionInterpretersV1} from "../../🛠️tools/🧰️native/🟦️.ts";
import {ownedNativeToolPortV1} from "../../🛠️tools/🧰️native/🔌️port/🎟️owned/🟦️.ts";
import {selectPackageManagerV1} from "../🔌️managers/📚️catalog/🟦️.ts";
import {fleetFetchContextV1} from "../../🛰️fleet-fetch/🟦️.ts";
import {fleetUvPortV1} from "../../🛰️fleet-fetch/🐍️uv/🟦️.ts";
import schema from "./🐍️python.schema.json" with {type:"json"};
import readySchema from "./🐍️readiness.schema.json" with {type:"json"};
import {pythonReadyWriterV1} from "./🐍️readiness.ts";
import {observePythonReadyV1} from "./🐍️observe.ts";

/** 👁️ Rechecks an existing Python environment under its store and project reader. */
export async function isOwnedPythonReadyV1(project:string,workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl):Promise<boolean>{
 requireIssuedResourceControlInvocationV1(control,invocation);
 const authority=readNativeCallerAuthorityV1(invocation.capabilities);
 if(!sameCallerCheckoutV1(authority.original,workspace))throw Error("Original Python checkout required");
 const root=authority.repositoryRoot,row=pythonProjectV1(project);
 const paths=[join(root,row.root,"pyproject.toml"),join(root,row.root,"uv.lock")],present=paths.map(existsSync);
 if(!present.some(Boolean))return true;
 if(!present.every(Boolean))return false;
 const limit=schema.definitions.Protocol.const.maximumInputBytes;
 const observer=()=>({maxBytes:limit,maxWork:Math.ceil(limit/65536)+5,chunkBytes:65536,cancelled:()=>control.signal.aborted,remainingMs:()=>checkResourceLeaseControl(control)??Number.MAX_SAFE_INTEGER,onProgress:()=>{checkResourceLeaseControl(control);}});
 const source:Awaited<ReturnType<typeof readPhysicalFileV1>>[]=[];
 try{
  for(const path of paths)source.push(await readPhysicalFileV1(path,observer()));
  const check=async()=>{
   for(const row of source){
    const current=await observePhysicalFileV1(row.claim.path,observer());
    if(current.sha256!==row.claim.sha256||current.byteLength!==row.claim.byteLength)throw Error("Original locked Python source changed");
   }
   checkResourceLeaseControl(control);
  };
  await check();
  const result=await withExistingRepositoryCacheStoreV1(root,"tools",invocation,control,async(tools,toolControl)=>
   withExistingRepositoryCacheStoreV1(root,"dependencies",invocation,toolControl,async(store,actual)=>{
    const host=toolchainHostV1();
    const plan=pythonEnvironmentV1({project,host,roots:{dependencies:store.root,tools:tools.root},manifestSha256:source[0]!.claim.sha256,lockSha256:source[1]!.claim.sha256});
    const policy=readNativeStorageReservationPolicyV1(store.storage,store.control);
    const resource=compilerStateResourceV1(join(store.root,"python","projects",project));
    requireNativeStoragePathV1(policy.root,plan.directory);
    const lease=await acquireResourceLease({directory:policy.leaseDirectory,resource,mode:"shared",signal:actual.signal,control:actual});
    try{
     await tools.recheck();
     await store.recheck();
     await check();
     const ready=await observePythonReadyV1(plan,host,source[0]!.claim.sha256,source[1]!.claim.sha256,actual);
     await tools.recheck();
     await store.recheck();
     await check();
     return ready;
    }finally{lease.release();}
   }));
  return result===true;
 }finally{for(const row of source)row.bytes.fill(0);}
}

/** 🐍️ Holds the original stores and project writer throughout locked Python synchronization. */
export async function prepareOwnedPythonDependenciesV1(project:string,workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl,reuseReady=false):Promise<void>{
 requireIssuedResourceControlInvocationV1(control,invocation);const authority=readNativeCallerAuthorityV1(invocation.capabilities);
 if(!sameCallerCheckoutV1(authority.original,workspace))throw Error("Original Python checkout required");
 const root=authority.repositoryRoot,row=pythonProjectV1(project),paths=[join(root,row.root,"pyproject.toml"),join(root,row.root,"uv.lock")],environment=scriptInvocationEnvironment(invocation,process.env),limit=schema.definitions.Protocol.const.maximumInputBytes;
 const observer=()=>({maxBytes:limit,maxWork:Math.ceil(limit/65536)+5,chunkBytes:65536,cancelled:()=>control.signal.aborted,remainingMs:()=>checkResourceLeaseControl(control)??Number.MAX_SAFE_INTEGER,onProgress:()=>{checkResourceLeaseControl(control);}});
 const source:Awaited<ReturnType<typeof readPhysicalFileV1>>[]=[];
 try{for(const path of paths)source.push(await readPhysicalFileV1(path,observer()));
 const check=async()=>{checkResourceLeaseControl(control);for(const row of source){const current=await observePhysicalFileV1(row.claim.path,observer());if(current.sha256!==row.claim.sha256||current.byteLength!==row.claim.byteLength)throw Error("Original locked Python source changed");}checkResourceLeaseControl(control);};await check();
 await withRepositoryToolingStoreV1(root,invocation,control,async(tools,toolControl)=>{
  const phase=nativeCallerPhaseV1(invocation,root,toolControl),port=ownedNativeToolPortV1(environment,phase.leaseControl),bounded=await pinnedUvEnvironmentV1(environment,tools.root,port,phase.leaseControl.signal);
  await phase.advance("native-dependencies:python-interpreter");await provisionInterpretersV1([pythonSeriesV1(project)],tools.root,port,phase.leaseControl.signal);await tools.recheck();await check();
  await withRepositoryCacheStoreV1(root,"dependencies",invocation,phase.leaseControl,async(store,storeControl)=>{
   const actual=nativeCallerPhaseV1(invocation,root,storeControl),host=toolchainHostV1(),selected=pythonEnvironmentV1({project,host,roots:{dependencies:store.root,tools:tools.root},manifestSha256:source[0]!.claim.sha256,lockSha256:source[1]!.claim.sha256}),policy=readNativeStorageReservationPolicyV1(store.storage,store.control);
   requireNativeStoragePathV1(policy.root,selected.directory);const lease=await acquireResourceLease({directory:policy.leaseDirectory,resource:compilerStateResourceV1(join(store.root,"python","projects",project)),mode:"exclusive",signal:actual.leaseControl.signal,control:actual.leaseControl});let failed=false,failure:unknown;
   try{const resource=compilerStateResourceV1(join(store.root,"python","projects",project)),proof=captureResourceLeaseWriterProofV1(lease,policy.leaseDirectory,resource,actual.leaseControl),ready=pythonReadyWriterV1({storageRoot:policy.root,directory:selected.directory,project,key:selected.key,leaseDirectory:policy.leaseDirectory,proof,control:actual.leaseControl});await store.recheck();await tools.recheck();await check();if(reuseReady&&await observePythonReadyV1(selected,host,source[0]!.claim.sha256,source[1]!.claim.sha256,actual.leaseControl)){await store.recheck();await tools.recheck();await check();}else{ready.invalidate();const env=Object.freeze({...bounded,...selected.variables,...authority.network.offline?{UV_OFFLINE:"1"}:{}}),child=ownedNativeToolPortV1(env,actual.leaseControl),fleet=fleetUvPortV1(fleetFetchContextV1(env,root),new TextDecoder("utf-8",{fatal:true}).decode(source[1]!.bytes),line=>console.log(line),undefined,env,()=>{actual.budget();actual.leaseControl.signal.throwIfAborted();}),command=selectPackageManagerV1("python").render("sync",{platform:process.platform,settings:{project:selected.root},lists:{groups:selected.groups}});
    await actual.advance("native-dependencies:python");try{await fleet.before(env as Record<string,string>);await child.run(command.executable,[...command.arguments],root,actual.leaseControl.signal);actual.budget();await fleet.after(env as Record<string,string>);}finally{await fleet.release();}await store.recheck();await tools.recheck();await check();const executable=join(selected.directory,process.platform==="win32"?"Scripts/python.exe":"bin/python"),version=(await child.capture(executable,["-I","-S","-B","-c","import sys;print('%d.%d.%d' % sys.version_info[:3])"],root,actual.leaseControl.signal)).trim();if(version!==pythonInterpreterV1(selected.series,host).version)throw Error("Pinned Python environment interpreter required");const binary=await observePhysicalFileV1(realpathSync(executable),{...observer(),maxBytes:readySchema.definitions.Protocol.const.maximumInterpreterBytes,maxWork:Math.ceil(readySchema.definitions.Protocol.const.maximumInterpreterBytes/65536)+5});await store.recheck();await tools.recheck();await check();ready.publish({version:1,project,key:selected.key,manifestSha256:source[0]!.claim.sha256,lockSha256:source[1]!.claim.sha256,host,interpreterSha256:binary.sha256,interpreterVersion:version});await actual.advance("native-dependencies:python-ready:"+selected.key);}
   }catch(error){failed=true;failure=error;}
   if(failed&&!actual.leaseControl.signal.aborted)try{await store.recheck();await tools.recheck();await check();}catch(error){if(!Object.is(failure,error))failure=new AggregateError([failure,error],"Python synchronization and final source check failed");}
   try{lease.release();}catch(error){if(failed&&!Object.is(failure,error))throw new AggregateError([failure,error],"Python synchronization and writer release failed");throw error;}if(failed)throw failure;
  });
 });
 }finally{for(const row of source)row.bytes.fill(0);}
}
