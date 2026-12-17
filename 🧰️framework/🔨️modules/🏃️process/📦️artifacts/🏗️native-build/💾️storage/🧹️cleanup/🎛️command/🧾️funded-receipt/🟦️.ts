import {createHash} from "node:crypto";
import {lstatSync} from "node:fs";
import {join,resolve} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import type {NativeStorageAllocationV1,NativeStorageChildRequestV1} from "../../../📜️journal/🟦️.ts";
import {readNativeImageRetirementFileV1} from "../../../📄️retirement-file/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

import imageSchema from "../../../🧬️schema/🔣️.json" with {type:"json"};

const protocol=schema.definitions.FundedStageReceiptProtocol.const;
type Binding=Readonly<{
 request:NativeStorageChildRequestV1;
 totalChargeBytes:number;
 owner:string;
 backingIdentity:string;
 allocatedBytes:number;
}>;
type Receipt=Readonly<{
 selection:Readonly<{allocation:string;parentIdentity:string;policySha256:string;totalChargeBytes:number}>;
 birth:Readonly<{backing:Readonly<{identity:string;filesystemBytes:number;allocatedBytes:number}>}>;
}>;
type Publication=Readonly<{version:1;receiptSha256:string;receiptStamp:string;allocation:string;parentIdentity:string;policySha256:string;totalChargeBytes:number;backingIdentity:string;allocatedBytes:number}>;
type Captured=Readonly<{path:string;filename:string;stamp:string;publication:Publication}>;
type ImageReceipt=Readonly<{filesystemBytes:number;maximumPhysicalBytes:number;fundedStageReceipt?:unknown}>;

function readStageReceipt(path:string,receiptSha256:string){
 const file=readNativeImageRetirementFileV1(path,protocol.maximumBytes);
 if(createHash("sha256").update(file.bytes).digest("hex")!==receiptSha256)throw Error("Original staged receipt digest required");
 return file;
}

function readBoundedBacking(directory:string,image:string,maximumPhysicalBytes:number){
 if(resolve(directory)!==directory||image!==join(directory,protocol.backingFilename))throw Error("Original bounded staged backing required");
 const row=lstatSync(image,{bigint:true}),folder=lstatSync(directory,{bigint:true}),allocated=row.blocks*BigInt(protocol.blockBytes),maximum=BigInt(maximumPhysicalBytes);
 if(!row.isFile()||row.isSymbolicLink()||row.nlink!==1n||!folder.isDirectory()||folder.isSymbolicLink()||row.dev!==folder.dev||row.size>maximum||allocated<0n||allocated>maximum)throw Error("Original bounded staged backing required");
 return {backingIdentity:row.dev+":"+row.ino,allocatedBytes:Number(allocated)};
}

function requireBoundReceipt(bytes:Buffer,request:NativeStorageChildRequestV1,publication:Publication,owner:string):void{
 const value=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes)) as unknown;
 const {totalChargeBytes,backingIdentity,allocatedBytes}=publication;
 requireNativeFundedStageReceiptV1(value,{request,owner,totalChargeBytes,backingIdentity,allocatedBytes});
}

/** 🧷️ Binds the staged receipt to exactly one issued funding record and its detached backing. */
export function requireNativeFundedStageReceiptV1(value:unknown,binding:Binding):void{
 if(validateJsonSchemaSubset(schema.definitions.FundedStageReceipt,value,schema).length)throw Error("Closed funded staged receipt required");
 const {selection,birth:{backing}}=value as Receipt,{request,totalChargeBytes,owner,backingIdentity,allocatedBytes}=binding;
 if(owner!==protocol.owner||selection.allocation!==request.allocation||selection.parentIdentity!==request.parentIdentity||selection.policySha256!==request.policySha256
  ||selection.totalChargeBytes!==totalChargeBytes||backing.identity!==backingIdentity||backing.filesystemBytes!==request.filesystemBytes
  ||backing.allocatedBytes!==allocatedBytes||allocatedBytes>request.maximumPhysicalBytes)throw Error("Original funded staged receipt and charge required");
}

/** 📌️ Captures only the authenticated staged receipt after the compiler publisher returns its verified digest. */
export function captureNativeFundedStageReceiptV1(request:NativeStorageChildRequestV1,image:string,proof:Readonly<{receiptSha256:string;totalChargeBytes:number;owner:string}>,check:()=>void):Captured{
 check();
 const path=join(request.directory,protocol.filename),{receiptSha256,totalChargeBytes}=proof;
 const file=readStageReceipt(path,receiptSha256),{allocation,parentIdentity,policySha256}=request;
 const backing=readBoundedBacking(request.directory,image,request.maximumPhysicalBytes);
 const publication=Object.freeze({version:1 as const,receiptSha256,receiptStamp:file.stamp,allocation,parentIdentity,policySha256,totalChargeBytes,...backing});
 requireBoundReceipt(file.bytes,request,publication,proof.owner);
 const capture=Object.freeze({path,filename:protocol.filename,stamp:file.stamp,publication});
 requireNativeFundedStageReceiptUnchangedV1(capture);
 check();
 return capture;
}

/** 🔐️ Verifies exact bounded bytes and file identity again under the retained Native cleanup writer. */
export function requireNativeFundedStageReceiptUnchangedV1(receipt:Captured):void{
 const current=readStageReceipt(receipt.path,receipt.publication.receiptSha256);
 if(current.stamp!==receipt.stamp)throw Error("Original funded staged receipt changed before cleanup");
}

/** 📂️ Reads the staged receipt that the original creator pinned in the durable Native image receipt. */
export function readPublishedNativeFundedStageReceiptV1(directory:string,image:string,receipt:ImageReceipt):Captured|undefined{
 const path=join(directory,protocol.filename),{fundedStageReceipt,filesystemBytes,maximumPhysicalBytes}=receipt;
 if(fundedStageReceipt===undefined){
  if(lstatSync(path,{throwIfNoEntry:false}))throw Error("Unbound funded staged receipt retained");
  return;
 }
 if(validateJsonSchemaSubset(imageSchema.definitions.PublishedFundedStageReceipt,fundedStageReceipt,imageSchema).length)throw Error("Exact published funded staged receipt binding required");
 const publication=Object.freeze({...fundedStageReceipt as Publication});
 const file=readStageReceipt(path,publication.receiptSha256);
 if(file.stamp!==publication.receiptStamp)throw Error("Published staged receipt file identity changed");
 const {allocation,parentIdentity,policySha256}=publication;
 const backing=readBoundedBacking(directory,image,maximumPhysicalBytes);
 if(backing.backingIdentity!==publication.backingIdentity)throw Error("Published staged backing identity changed");
 const request={version:1 as const,directory,allocation,parentIdentity,policySha256,filesystemBytes,maximumPhysicalBytes};
 requireBoundReceipt(file.bytes,request,publication,protocol.owner);
 return Object.freeze({path,filename:protocol.filename,stamp:file.stamp,publication});
}

/** 🪪️ Checks that durable stage evidence belongs to the actual cleanup-authorized parent allocation. */
export function requirePublishedNativeFundedStageAllocationV1(publication:Publication,request:NativeStorageChildRequestV1,allocation:NativeStorageAllocationV1):void{
 if(allocation.child!==request||allocation.phase!=="committed"||allocation.kind!=="compiler-state"||allocation.owner!==protocol.owner
  ||allocation.id!==publication.allocation||request.allocation!==publication.allocation||allocation.bytes!==publication.totalChargeBytes
  ||request.parentIdentity!==publication.parentIdentity||request.policySha256!==publication.policySha256||publication.allocatedBytes>request.maximumPhysicalBytes)throw Error("Published stage belongs to a different held parent allocation");
}
