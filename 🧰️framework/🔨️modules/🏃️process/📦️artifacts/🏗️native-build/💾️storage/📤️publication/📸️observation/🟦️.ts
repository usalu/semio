import{captureNativeBackingIdentityV1,sameNativeBackingIdentityV1}from"../../🪪️backing/🔐️identity/🟦️.ts";
import { refuseNativeBuildV1 } from "../../../📖️texts/🟦️.ts";
import{lstatSync}from"node:fs";
import {nativeStatfsSyncV1} from "../../🌐️platform/📋️contract/📐️statfs/🟦️.ts";
import{readNativeBootSessionV1,readNativeImageAncestryV1,requireNativeImageAncestryBindingV1}from"../../🌐️platform/🥾️boot/🟦️.ts";
import{bindPublishedNativeImageMountDirectoryV1,captureNativeImageBackingAncestryV1,requireNativeImageMountDirectoryV1}from"../../🌐️platform/📋️contract/📂️mount/🟦️.ts";
import type{ResourceLeaseControl}from"../../../../../🔒️leases/🟦️.ts";
import{join}from"node:path";
import{createHash}from"node:crypto";
import{nativeStorageBackendOfDirectoryV1,nativeStorageMountedAtV1,nativeStoragePublicationReceiptViolationsV1,nativeStoragePublicationV1}from"../../🔌️backends/📋️contract/🟦️.ts";
import{nativeImageRootV1,nativeImageAttachedV1}from"../../🌐️platform/📋️contract/🟦️.ts";
import{nativeImageBackingAllocatedBytesV1,nativeImageBackingPhysicalBytesV1}from"../../🪶️extent/🟦️.ts";
import{readNativeImageRetirementFileV1}from"../../📄️retirement-file/🟦️.ts";
import{readNativeImagePublicationRequestV1}from"../🟦️.ts";
import{observeNativeDirectoryStateV1,readNativeDirectoryAnchorFileV1}from"../../📁️directory/🟦️.ts";
import type{NativeImagePublicationOptionsV1}from"../🎛️owner/🟦️.ts";
type ObservationOptions=Pick<NativeImagePublicationOptionsV1,"directory"|"maximumPhysicalBytes">;

/** 🪪️ A held directory may remap its device only when its published placeholder still identifies the attached original. */
function directoryPublicationRemapV1(directory:string,receipt:any,bindMounted:boolean):boolean{
 if(!bindMounted||nativeStorageBackendOfDirectoryV1(directory).id!=="directory-partition")return false;
 try{const anchor=readNativeDirectoryAnchorFileV1(directory),published=receipt.mountDirectory,held=anchor.underlying;return String(receipt.dev)===held.dev&&published?.dev===held.dev&&published?.ino===held.ino&&published?.mode===held.mode&&receipt.filesystemBytes===anchor.filesystemBytes&&receipt.maximumPhysicalBytes===anchor.maximumPhysicalBytes&&observeNativeDirectoryStateV1(directory)==="attached";}catch{return false;}
}

function readObservedNativeImagePublicationV1(options:ObservationOptions,check:()=>void,bindMounted:boolean){
 check();
 const directory=lstatSync(options.directory,{bigint:true});
 const image=join(options.directory,nativeStorageBackendOfDirectoryV1(options.directory).backingFilename);
 const backing=lstatSync(image,{bigint:true}),rootPath=nativeImageRootV1(options.directory),root=lstatSync(rootPath,{bigint:true});
 const receiptPath=join(options.directory,"image.json");
 const record=readNativeImageRetirementFileV1(receiptPath,4096);check();
 const mountedBackend=nativeStorageMountedAtV1(options.directory);
 const receipt=JSON.parse(record.bytes.toString()),asif=mountedBackend&&receipt.format==="asif",identity=asif?captureNativeBackingIdentityV1(image):undefined,allocated=(asif?nativeImageBackingPhysicalBytesV1(backing):nativeImageBackingAllocatedBytesV1(backing));
 const remapped=String(receipt.dev)!==String(backing.dev)&&directoryPublicationRemapV1(options.directory,receipt,bindMounted);
 if(nativeStoragePublicationReceiptViolationsV1(options.directory,receipt).length||
  !directory.isDirectory()||directory.isSymbolicLink()||!root.isDirectory()||root.isSymbolicLink()||
  !backing.isFile()||backing.isSymbolicLink()||backing.nlink!==1n||backing.dev!==directory.dev||
  (!(mountedBackend&&bindMounted)&&String(receipt.dev)!==String(backing.dev)&&!remapped)||
  String(receipt.ino)!==String(backing.ino)||(!asif&&BigInt(receipt.size)!==backing.size)||(asif&&(identity?.format!=="asif"||identity.dev!==String(backing.dev)||identity.ino!==String(backing.ino)))||backing.size<1n||
  allocated<1n||(!asif&&backing.size>BigInt(options.maximumPhysicalBytes))||allocated>BigInt(options.maximumPhysicalBytes))
  throw refuseNativeBuildV1("invalid","storage.exact-bounded-current-published-backing-required");
 const initialState=nativeImageAttachedV1(image,rootPath)?"mounted":"inactive";check();
 const request=readNativeImagePublicationRequestV1({version:1,purpose:"current-exact-publication",initialState,
  receiptSha256:createHash("sha256").update(record.bytes).digest("hex"),
  directory:{dev:String(directory.dev),ino:String(directory.ino)},
  backing:{dev:String(backing.dev),ino:String(backing.ino),size:Number(backing.size),allocatedBytes:Number(allocated),...asif?{format:"asif" as const}:{}},
  root:{dev:String(root.dev),ino:String(root.ino)}});
 const verify=()=>{
  check();
  const afterDirectory=lstatSync(options.directory,{bigint:true}),afterBacking=lstatSync(image,{bigint:true}),afterRoot=lstatSync(rootPath,{bigint:true});
  const afterRecord=readNativeImageRetirementFileV1(receiptPath,4096);
  if(afterDirectory.dev!==directory.dev||afterDirectory.ino!==directory.ino||afterBacking.dev!==backing.dev||
   afterBacking.ino!==backing.ino||afterBacking.nlink!==1n||
   (asif?!sameNativeBackingIdentityV1(identity!,captureNativeBackingIdentityV1(image))||nativeImageBackingPhysicalBytesV1(afterBacking)>BigInt(options.maximumPhysicalBytes):afterBacking.size!==backing.size||nativeImageBackingAllocatedBytesV1(afterBacking)!==allocated)||afterRoot.dev!==root.dev||afterRoot.ino!==root.ino||
   afterRecord.stamp!==record.stamp||!afterRecord.bytes.equals(record.bytes)||(remapped&&!directoryPublicationRemapV1(options.directory,receipt,bindMounted)))
   throw refuseNativeBuildV1("failed","storage.observed-publication-facts-changed-under-custody");
  check();
 };
 return {request,receipt,image,rootPath,mountedBackend,verify};
}

/** 📷️ Captures the current published receipt and unchanged physical identities while the caller holds the image lease. */
export function captureObservedNativeImagePublicationV1(options:ObservationOptions,check:()=>void){
 const observed=readObservedNativeImagePublicationV1(options,check,false);
 observed.verify();
 return observed.request;
}

function requireNativeImageMountAssociationV1(information:Record<string,unknown>,image:string,root:string):void{
 if(!Array.isArray(information.images))throw refuseNativeBuildV1("invalid","storage.complete-kernel-image-inventory-required");
 let count=0;
 for(const entry of information.images){
  if(!entry||typeof entry!=="object"||!Array.isArray(entry["system-entities"]))throw refuseNativeBuildV1("invalid","storage.complete-kernel-image-entities-required");
  for(const entity of entry["system-entities"]){
   if(!entity||typeof entity!=="object")throw refuseNativeBuildV1("invalid","storage.complete-kernel-image-entity-required");
   if(entity["mount-point"]!==root)continue;
   if(entry["image-path"]!==image||typeof entity["dev-entry"]!=="string"||!/^\/dev\/disk[0-9]+(?:s[0-9]+)*$/u.test(entity["dev-entry"]))
    throw refuseNativeBuildV1("invalid","storage.original-mounted-image-association-required");
   count++;
  }
 }
 if(count!==1)throw refuseNativeBuildV1("invalid","storage.one-exact-mounted-image-association-required");
}

/** 🪢️ Resolves the mounted reader under the held image lease, including a changed device number after reboot. */
export async function captureMountedNativeImagePublicationV1(
 options:ObservationOptions,check:()=>void,control:ResourceLeaseControl,
){
 const observed=readObservedNativeImagePublicationV1(options,check,true);
 const {request,receipt,image,rootPath}=observed;
 if(observed.mountedBackend){
  const checkAncestry=captureNativeImageBackingAncestryV1(options.directory);
  requireNativeImageAncestryBindingV1({published:receipt.ancestry,current:readNativeImageAncestryV1(options.directory)});
  const underlying=bindPublishedNativeImageMountDirectoryV1({published:receipt.mountDirectory,
   publishedBackingDevice:String(receipt.dev),currentBackingDevice:request.backing.dev});
  if(String(receipt.dev)!==request.backing.dev&&await readNativeBootSessionV1(control,options.directory)===receipt.bootSession)
   throw refuseNativeBuildV1("failed","storage.original-published-device-changed-within-its-boot");
  if(request.initialState==="mounted"){
   requireNativeImageMountAssociationV1(await nativeStoragePublicationV1(options.directory).information(options.directory,control),image,rootPath);
   const capacity=nativeStatfsSyncV1(rootPath,{bigint:true});
   if(capacity.blocks*capacity.bsize!==BigInt(receipt.filesystemBytes))throw refuseNativeBuildV1("invalid","storage.exact-mounted-filesystem-capacity-required");
  }else requireNativeImageMountDirectoryV1(rootPath,underlying);
  checkAncestry();
 }
 observed.verify();
 return request;
}
