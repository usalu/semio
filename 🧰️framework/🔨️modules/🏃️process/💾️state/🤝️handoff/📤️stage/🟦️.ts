import {constants} from "node:fs";
import {lstat,open} from "node:fs/promises";
import {dirname} from "node:path";
import {observePhysicalFileV1} from "../../../../📁️filesystem/🧾️observation/🟦️.ts";
import {withArtifactDescriptorV1} from "../../../../📁️filesystem/🧾️observation/📁️descriptor/🟦️.ts";
import type {NativeStoragePolicyV1} from "../../../📦️artifacts/🏗️native-build/💾️storage/📜️journal/🟦️.ts";
import type {NativeExistingImageReadV1,NativeImageStorageV1} from "../../../📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts";
import {syncNativeImageMetadataV1,withNativeImageMetadataV1} from "../../../📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🧾️metadata/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../🔒️leases/🟦️.ts";
import type {ScriptInvocation} from "../../../📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {captureNativePersistentStateExistingBackingContentV1,streamNativePersistentStateExistingBackingV1} from "../../🟦️.ts";
import {readNativePersistentStateTransferStageV1,withNativePersistentStateTransferStageTaskV1,type NativePersistentStateTransferStageV1} from "../🟦️.ts";

const chunkBytes=1048576;
type StageAccess=Readonly<{stage:NativePersistentStateTransferStageV1;parent:NativeImageStorageV1;invocation:ScriptInvocation;control:ResourceLeaseControl}>;
type StageContent=Readonly<{sha256:string;byteLength:number}>;
type StateTransferBackingWriteV1=StageAccess&Readonly<{
 source:Readonly<{read:NativeExistingImageReadV1;parentPolicy:NativeStoragePolicyV1}>;
 progress?:(bytes:number,totalBytes:number)=>void;
}>;

async function openStage(path:string){
 const flags=constants.O_RDWR|constants.O_NOFOLLOW|constants.O_NONBLOCK;
 try{return await open(path,flags|constants.O_CREAT|constants.O_EXCL,0o600);}
 catch(error){if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error;return open(path,flags);}
}

async function verifyStage(path:string,expected:StageContent,control:ResourceLeaseControl){
 const check=()=>checkResourceLeaseControl(control),read=()=>lstat(path,{bigint:true});
 check();
 const initial=await read(),directory=await lstat(dirname(path),{bigint:true});
 if(!initial.isFile()||initial.isSymbolicLink()||initial.nlink!==1n||initial.size!==BigInt(expected.byteLength)||!directory.isDirectory()||directory.isSymbolicLink()||initial.dev!==directory.dev)throw Error("Exact complete State stage required");
 const observed=await observePhysicalFileV1(path,{maxBytes:expected.byteLength,maxWork:2*Math.ceil(expected.byteLength/chunkBytes)+8,chunkBytes,cancelled:()=>control.signal.aborted,remainingMs:()=>control.remainingMilliseconds()??Number.MAX_SAFE_INTEGER,onProgress:check});
 const final=await read(),currentDirectory=await lstat(dirname(path),{bigint:true});
 check();
 if(!final.isFile()||final.isSymbolicLink()||final.nlink!==1n||final.dev!==initial.dev||final.ino!==initial.ino||final.size!==initial.size||final.mtimeNs!==initial.mtimeNs||final.ctimeNs!==initial.ctimeNs||!currentDirectory.isDirectory()||currentDirectory.isSymbolicLink()||currentDirectory.dev!==directory.dev||currentDirectory.ino!==directory.ino||observed.sha256!==expected.sha256||observed.byteLength!==expected.byteLength)throw Error("Staged State backing verification failed");
 return Object.freeze({...expected,path,dev:String(final.dev),ino:String(final.ino),mtimeNs:String(final.mtimeNs),ctimeNs:String(final.ctimeNs)});
}

/** 🪪️ Observes stable complete backing evidence inside the exact State staging gate. */
export function observeNativePersistentStateTransferReadyBackingV1({stage,parent,invocation,control}:StageAccess){
 return withNativePersistentStateTransferStageTaskV1(stage,parent,invocation,control,async actual=>{
  const {path,source}=await readNativePersistentStateTransferStageV1(stage,parent,invocation,actual);
  return verifyStage(path,source,actual);
 });
}

/** 🪣️ Streams the authenticated inactive State into the exact charged stage and verifies all retained bytes before returning. */
export function writeNativePersistentStateTransferBackingV1(input:StateTransferBackingWriteV1):Promise<Readonly<{sha256:string;byteLength:number}>>{
 const {stage,parent,source,invocation,control,progress}=input,read=source.read,parentPolicy=Object.freeze({...source.parentPolicy});
 return withNativePersistentStateTransferStageTaskV1(stage,parent,invocation,control,stageControl=>withNativeImageMetadataV1(parent,stageControl,async(metadata,actual)=>{
  const {path,source:expected}=await readNativePersistentStateTransferStageV1(stage,parent,invocation,actual),check=()=>checkResourceLeaseControl(actual);
  const sourceProof=await captureNativePersistentStateExistingBackingContentV1({read,parentPolicy,invocation,control:actual});
  if(sourceProof.byteLength!==expected.byteLength||sourceProof.sha256!==expected.sha256)throw Error("Original State backing differs from the handoff claim");
  const bytes=new Uint8Array(chunkBytes),zero=Buffer.alloc(chunkBytes);
  await withArtifactDescriptorV1(()=>openStage(path),async target=>{
   try{
    check();
    const initial=await target.stat(),namedInitial=await lstat(path),directory=await lstat(dirname(path));
    if(!initial.isFile()||initial.nlink!==1||!Number.isSafeInteger(initial.size)||initial.size>expected.byteLength||!namedInitial.isFile()||namedInitial.isSymbolicLink()||namedInitial.nlink!==1||namedInitial.dev!==initial.dev||namedInitial.ino!==initial.ino||!directory.isDirectory()||directory.isSymbolicLink()||directory.dev!==initial.dev)throw Error("Exact bounded State stage file required");
    const originalLength=initial.size;
    const sourceClaim=await streamNativePersistentStateExistingBackingV1({read,parentPolicy,invocation,control:actual},async(chunk,position)=>{
     check();
     if(position+chunk.length>expected.byteLength)throw Error("Original State backing exceeds the handoff claim");
     const prefix=Math.min(chunk.length,Math.max(0,originalLength-position));
     for(let offset=0;offset<prefix;){
      const result=await target.read(bytes,offset,prefix-offset,position+offset);
      check();
      if(!result.bytesRead)throw Error("Retained State stage prefix shortened");
      for(let i=offset;i<offset+result.bytesRead;i++)if(bytes[i]!==chunk[i])throw Error("Retained State stage prefix differs from the original backing");
      offset+=result.bytesRead;
     }
     const remainder=Buffer.from(chunk.buffer,chunk.byteOffset+prefix,chunk.length-prefix);
     if(remainder.equals(zero.subarray(0,remainder.length)))return;
     for(let offset=prefix;offset<chunk.length;){
      const result=await target.write(chunk,offset,chunk.length-offset,position+offset);
      check();
      if(!result.bytesWritten)throw Error("State stage write stalled");
      offset+=result.bytesWritten;
     }
    },progress);
    if(sourceClaim.byteLength!==expected.byteLength||sourceClaim.sha256!==expected.sha256)throw Error("Original State backing differs from the handoff claim");
    const length=(await target.stat()).size;
    if(length>expected.byteLength)throw Error("State stage exceeds the handoff claim");
    if(length<expected.byteLength)await target.truncate(expected.byteLength);
    await target.sync();
    check();
    const completed=await target.stat(),named=await lstat(path);
    if(completed.dev!==initial.dev||completed.ino!==initial.ino||completed.nlink!==1||completed.size!==expected.byteLength||!named.isFile()||named.isSymbolicLink()||named.nlink!==1||named.dev!==completed.dev||named.ino!==completed.ino)throw Error("Original State stage backing changed");
    await verifyStage(path,expected,actual);
   }finally{bytes.fill(0);}
  });
  await syncNativeImageMetadataV1(metadata,dirname(path),actual);
  await readNativePersistentStateTransferStageV1(stage,parent,invocation,actual);
  return Object.freeze({...expected});
 }));
}
