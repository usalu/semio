import{detachTestMountV1}from"../../../../💿️image-detach/🧪️tests/🧰️helper/🟦️.ts";
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {open} from "node:fs/promises";
import {join} from "node:path";
import {createIssuedResourceControlV1} from "../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import {hermeticScratchRootV1} from "../../../../🧪️testing/🧰️toolchain/🧼️hermetic/🟦️.ts";
import {declareBuildTestEnvelopeV1,withBuildTestInvocationV1} from "../../../../🧪️testing/📥️invocation/🟦️.ts";
import {openNativePlatformStorageV1,withNativePlatformExistingImageReadV1} from "../../../../📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts";
import {captureNativePersistentStateExistingBackingContentV1,withNativePersistentStateTaskV1,withNativePersistentStateV1} from "../../../🟦️.ts";
import {persistentStateLayoutV1} from "../../../📋️layout/🟦️.ts";
import {readNativePersistentStateTransferActivationV1,readNativePersistentStateTransferStageV1,withNativePersistentStateTransferActivationV1,withNativePersistentStateTransferStageTaskV1,withNativePersistentStateTransferStageV1} from "../../🟦️.ts";
import {observeNativePersistentStateTransferReadyBackingV1,writeNativePersistentStateTransferBackingV1} from "../🟦️.ts";

import {withNativePersistentStateTransferredDataV1} from "../../../📂️data/🤝️transfer/🟦️.ts";
import {bindNativePersistentStateTransferredBackingV1} from "../../📤️publication/📜️binding/🟦️.ts";
import {withNativePersistentStateImportedBackingV1} from "../../📤️publication/🍎️native/🟦️.ts";

import {readNativePersistentStateTransferCompletionV1,settleNativePersistentStateTransferV1,withNativePersistentStateTransferCompletionV1} from "../../📤️publication/🧾️settlement/🟦️.ts";

import {releaseNativePersistentStateSourceV1,recheckNativePersistentStateReleaseProofV1,withNativePersistentStateReleaseProofV1} from "../../📥️source/🟦️.ts";

declareBuildTestEnvelopeV1({owner:"test:state-transfer-stage",maximumElapsedMilliseconds:180000,capabilities:{}});

test.skipIf(process.platform!=="darwin")("State settles the imported backing, opens ordinary State and releases the exact old charge",()=>withBuildTestInvocationV1(async invocation=>{
 const scratch=realpathSync(mkdtempSync(join(hermeticScratchRootV1("stage"),"st-"))),leaseDirectory=join(scratch,"l");
 mkdirSync(leaseDirectory);
 const control=createIssuedResourceControlV1(invocation,"cache:state-transfer-stage",300000);
 const filesystemBytes=1536*1024*1024,maximumPhysicalBytes=filesystemBytes+1024*1024;
 const options=(directory:string)=>({directory,leaseDirectory,filesystemBytes,maximumPhysicalBytes,control});
 const policy=(root:string)=>({version:1 as const,root,leaseDirectory,capacityBytes:maximumPhysicalBytes,maximumWorkspaceBytes:filesystemBytes,maximumArtifactBytes:root===destinationRoot?Math.floor(filesystemBytes*3/4):filesystemBytes});
 const sourceDirectory=join(scratch,"s"),destinationDirectory=join(scratch,"d"),root=join(sourceDirectory,"m"),destinationRoot=join(destinationDirectory,"m");
 const layout=persistentStateLayoutV1(root),destinationLayout=persistentStateLayoutV1(destinationRoot),backing=join(layout.directory,"fixed.dmg");
 const detach=(mount:string,file:string)=>{
  if(!existsSync(mount)||!existsSync(file)||lstatSync(mount).dev===lstatSync(file).dev)return;
  const result=detachTestMountV1(mount);
  expect(result.status,result.stderr).toBe(0);
 };
 try{
  const owner=await openNativePlatformStorageV1(options(sourceDirectory));
  try{
   await withNativePersistentStateV1({parent:owner,parentPolicy:policy(root),invocation,control},(scope,actual)=>withNativePersistentStateTaskV1(scope,invocation,actual,async data=>{
    writeFileSync(join(data.directory,"proof"),"original private State");
   }));
  }finally{await owner.close();}
  detach(layout.root,backing);
  const destination=await openNativePlatformStorageV1(options(destinationDirectory));
  try{
   await withNativePlatformExistingImageReadV1(options(sourceDirectory),async read=>{
    const parentPolicy=policy(root),source=await captureNativePersistentStateExistingBackingContentV1({read,parentPolicy,invocation,control}),request={parent:destination,parentPolicy:policy(destinationRoot),invocation,control,source};
    let stagedPath:string|undefined;
    await withNativePersistentStateTransferStageV1(request,(stage,actual)=>withNativePersistentStateTransferStageTaskV1(stage,destination,invocation,actual,async taskControl=>{
     const {path}=await readNativePersistentStateTransferStageV1(stage,destination,invocation,taskControl);
     const original=await open(backing,"r"),prefix=new Uint8Array(4096);
     try{expect((await original.read(prefix,0,prefix.length,0)).bytesRead).toBe(prefix.length);}finally{await original.close();}
     writeFileSync(path,prefix,{flag:"wx",mode:0o600});
     stagedPath=path;
    }));
    await withNativePersistentStateTransferStageV1(request,async(stage,actual)=>{
     expect(await writeNativePersistentStateTransferBackingV1({stage,parent:destination,source:{read,parentPolicy},invocation,control:actual})).toEqual(source);
    });
    if(!stagedPath)throw Error("Expected private State stage");
    const ready=await withNativePersistentStateTransferStageV1(request,(stage,actual)=>observeNativePersistentStateTransferReadyBackingV1({stage,parent:destination,invocation,control:actual}));
    const identity=lstatSync(stagedPath,{bigint:true});
    expect(ready).toEqual({...source,path:stagedPath,dev:String(identity.dev),ino:String(identity.ino),mtimeNs:String(identity.mtimeNs),ctimeNs:String(identity.ctimeNs)});
    const python="import hashlib,sys\nh=hashlib.sha256()\nwith open(sys.argv[1],'rb') as f:\n for block in iter(lambda:f.read(1048576),b''): h.update(block)\nprint(h.hexdigest())";
    const copy=spawnSync("repo",["tools","exec","--light","python","--","-c",python,stagedPath],{encoding:"utf8"});
    expect(copy.status,copy.stderr).toBe(0);
    expect(copy.stdout.trim()).toBe(source.sha256);
    const staged=lstatSync(stagedPath);expect(staged.blocks*512).toBeLessThan(staged.size);
    expect(existsSync(destinationLayout.directory)).toBe(false);
    const incoming={version:1 as const,...ready};
    const {sha256,byteLength,dev,ino,mtimeNs}=incoming;
    const activationRequest={...request,incoming:{version:1 as const,sha256,byteLength,dev,ino,mtimeNs}};
    const importState=()=>withNativePersistentStateTransferActivationV1(activationRequest,(activation,actual)=>withNativePersistentStateImportedBackingV1({activation,parent:destination,invocation,control:actual,leaseDirectory},async(_proof,child,childControl)=>{
     expect(child.root).toBe(destinationLayout.root);
     expect(readFileSync(join(child.root,"data","proof"),"utf8")).toBe("original private State");
     const held=await readNativePersistentStateTransferActivationV1(activation,destination,invocation,childControl);
     expect(held.reservation.allocation.phase).toBe("reserved");
     expect(held.nativeReceiptSha256).toMatch(/^[a-f0-9]{64}$/u);
     return held.reservation.allocation.id;
    }));
    const allocation=await importState();
    expect(await importState()).toBe(allocation);
    expect(existsSync(stagedPath)).toBe(false);
    const commitState=()=>withNativePersistentStateTransferActivationV1(activationRequest,(activation,actual)=>withNativePersistentStateImportedBackingV1({activation,parent:destination,invocation,control:actual,leaseDirectory},(proof,child,childControl)=>withNativePersistentStateTransferredDataV1({activation,proof,parent:destination,child,invocation,control:childControl},async(data,dataControl)=>{
     const binding=await bindNativePersistentStateTransferredBackingV1({activation,proof,data,parent:destination,child,invocation,control:dataControl});
     expect(binding.allocation).toBe(allocation);
     expect((await readNativePersistentStateTransferActivationV1(activation,destination,invocation,dataControl)).allocationPhase).toBe("committed");
     expect(JSON.parse(readFileSync(join(child.root,"data.binding.json"),"utf8")).directory).toBe(join(child.root,"data"));
     expect(readFileSync(join(child.root,"data","proof"),"utf8")).toBe("original private State");
     return binding;
    })));
    const committed=await commitState();
    expect(await commitState()).toEqual(committed);
    expect(JSON.parse(readFileSync(destinationLayout.binding,"utf8"))).toEqual(committed);
    const settle=()=>settleNativePersistentStateTransferV1({parent:destination,parentPolicy:policy(destinationRoot),invocation,control});
    expect(await settle()).toBe(true);
    expect(await settle()).toBe(false);
    const completed=await withNativePersistentStateTransferCompletionV1({parent:destination,parentPolicy:policy(destinationRoot),invocation,control},(proof,actual)=>readNativePersistentStateTransferCompletionV1(proof,invocation,actual));
    expect(completed.source).toEqual(source);
    expect(completed.destinationSha256).toMatch(/^[a-f0-9]{64}$/u);
    const sourceOwner=await openNativePlatformStorageV1(options(sourceDirectory));
    try{
     await withNativePersistentStateTransferCompletionV1({parent:destination,parentPolicy:policy(destinationRoot),invocation,control},async(completion,actual)=>{
      const request={parent:sourceOwner,parentPolicy:policy(root),completion,invocation,control:actual};
      await releaseNativePersistentStateSourceV1(request);
      await releaseNativePersistentStateSourceV1(request);
      await withNativePersistentStateReleaseProofV1(request,(proof,released)=>recheckNativePersistentStateReleaseProofV1(proof,sourceOwner,invocation,released));
      expect(existsSync(layout.directory)).toBe(false);
      expect(existsSync(layout.binding)).toBe(false);
     });
    }finally{await sourceOwner.close();}
    await withNativePersistentStateV1({parent:destination,parentPolicy:policy(destinationRoot),invocation,control},(scope,actual)=>withNativePersistentStateTaskV1(scope,invocation,actual,async data=>{
     expect(data.directory).toBe(destinationLayout.data);
     expect(readFileSync(join(data.directory,"proof"),"utf8")).toBe("original private State");
    }));
   });
  }finally{await destination.close();}
 }finally{
  detach(layout.root,backing);
  detach(root,join(sourceDirectory,"fixed.dmg"));
  detach(destinationLayout.root,join(destinationLayout.directory,"fixed.dmg"));
  detach(destinationRoot,join(destinationDirectory,"fixed.dmg"));
  rmSync(scratch,{recursive:true,force:true});
 }
}),330000);
