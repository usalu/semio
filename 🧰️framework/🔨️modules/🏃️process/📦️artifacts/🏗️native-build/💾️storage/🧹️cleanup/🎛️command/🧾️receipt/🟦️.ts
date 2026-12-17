import{closeSync,constants,fsyncSync,fstatSync,lstatSync,openSync,readSync,writeSync}from"node:fs";
import{join,resolve}from"node:path";
import{requireMaterializedPathV1,requireResourceLeaseWriterProofV1,resourceLeasePathV1,type ResourceLeaseControl,type ResourceLeaseWriterProofV1}from"../../../../../../🔒️leases/🟦️.ts";
import{validateJsonSchemaSubset}from"../../../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import imageSchema from"../../../🧬️schema/🔣️.json" with{type:"json"};
import mountSchema from"../../../🌐️platform/📋️contract/📂️mount/🧬️schema/🔣️.json" with{type:"json"};
import receiverSchema from"../../📥️receiver/🧬️schema/🔣️.json" with{type:"json"};

export type PersistentNativeReceiptPublicationV1=Readonly<{directory:string;leaseDirectory:string;proof:ResourceLeaseWriterProofV1;control:ResourceLeaseControl;bytes:Uint8Array;checkParent:()=>void}>;
/** 🧾️ Completes the exact authored receipt under the original exclusive child writer and checked parent. */
export function publishPersistentNativeReceiptV1(input:PersistentNativeReceiptPublicationV1):void{
 const{directory,leaseDirectory,proof,control,checkParent}=input,bytes=Buffer.from(input.bytes),path=join(directory,"image.json"),resource="native-fixed-image:"+directory;
 if(resolve(directory)!==directory||requireMaterializedPathV1(path)!==path||typeof checkParent!=="function"||!bytes.length||bytes.length>receiverSchema.definitions.Protocol.const.maximumReceiptBytes)throw Error("Exact bounded Native receipt publication required");
 let value:unknown;try{value=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes));}catch{throw Error("Valid Native receipt DATA required");}
 if(validateJsonSchemaSubset(imageSchema.definitions.ImageReceipt,value,imageSchema,[mountSchema]).length)throw Error("Schema-valid Native receipt required");
 if(Object.hasOwn(value as object,"fundedStageReceipt"))throw Error("Actual authenticated funded creator must publish its stage receipt");
 const check=()=>{requireResourceLeaseWriterProofV1(proof,{directory:leaseDirectory,resource,path:resourceLeasePathV1(leaseDirectory,resource)},control);checkParent();};
 check();const original=lstatSync(directory,{bigint:true});if(!original.isDirectory()||original.isSymbolicLink())throw Error("Exact Native receipt parent directory required");
 const verifyParent=()=>{check();const now=lstatSync(directory,{bigint:true});if(!now.isDirectory()||now.isSymbolicLink()||now.dev!==original.dev||now.ino!==original.ino)throw Error("Native receipt parent changed");};
 verifyParent();let fd:number;try{fd=openSync(path,constants.O_RDWR|constants.O_CREAT|constants.O_EXCL|(constants.O_NOFOLLOW??0),0o600);}catch(error){if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error;fd=openSync(path,constants.O_RDWR|(constants.O_NOFOLLOW??0));}
 try{
  const initial=fstatSync(fd,{bigint:true});if(!initial.isFile()||initial.nlink!==1n||initial.dev!==original.dev||initial.size>BigInt(bytes.length))throw Error("Exact bounded Native receipt file required");
  const verify=(size:bigint)=>{verifyParent();const descriptor=fstatSync(fd,{bigint:true}),named=lstatSync(path,{bigint:true});if(!descriptor.isFile()||descriptor.nlink!==1n||descriptor.dev!==initial.dev||descriptor.ino!==initial.ino||descriptor.size!==size||named.isSymbolicLink()||named.dev!==initial.dev||named.ino!==initial.ino||named.nlink!==1n||named.size!==size)throw Error("Native receipt identity changed");};
  const length=Number(initial.size),prefix=Buffer.alloc(length);let read=0;while(read<length){const n=readSync(fd,prefix,read,length-read,read);if(!n)throw Error("Incomplete Native receipt read");read+=n;}verify(initial.size);if(!prefix.equals(bytes.subarray(0,length)))throw Error("Foreign Native receipt retained");
  let offset=length;while(offset<bytes.length){verify(BigInt(offset));const n=writeSync(fd,bytes,offset,bytes.length-offset,offset);if(!n)throw Error("Incomplete Native receipt write");offset+=n;}verify(BigInt(bytes.length));fsyncSync(fd);verify(BigInt(bytes.length));const complete=Buffer.alloc(bytes.length);let at=0;while(at<complete.length){const n=readSync(fd,complete,at,complete.length-at,at);if(!n)throw Error("Incomplete Native receipt verification");at+=n;}if(!complete.equals(bytes))throw Error("Native receipt content changed");verify(BigInt(bytes.length));
 }finally{closeSync(fd);}
 verifyParent();const folder=openSync(directory,constants.O_RDONLY|(constants.O_NOFOLLOW??0)|(constants.O_DIRECTORY??0));try{const current=fstatSync(folder,{bigint:true});if(!current.isDirectory()||current.dev!==original.dev||current.ino!==original.ino)throw Error("Native receipt directory descriptor changed");fsyncSync(folder);verifyParent();}finally{closeSync(folder);}
}
