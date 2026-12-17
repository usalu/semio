import {lstatSync} from "node:fs";
import {captureOwnedCommandV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {requireIssuedResourceControlInvocationV1,readIssuedScriptProcessEnvelopeV1,type ScriptInvocation} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {readNativeCallerAuthorityV1} from "../../../../../📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {posix} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {nativeImageInventoryV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/📥️information/🟦️.ts";
import {inventoryNativeImageShardMountsV1,parseNativeImageMountTableV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🔎️inventory/🟦️.ts";
import schema from "./🧬️schema.json" with {type:"json"};

type RequestV1=Readonly<{version:1;image:string;mountPoint:string}>;
export type DarwinCompilerMountObservationV1=Readonly<{version:1;image:string;mountPoint:string;imageDevice:string;volumeDevice:string}>;

/** 🔎️ Correlates one requested compiler image against complete Darwin kernel inventories without issuing custody. */
export function observeDarwinCompilerMountV1(request:unknown,imagePlist:string,mountTable:string):DarwinCompilerMountObservationV1{
 if(validateJsonSchemaSubset(schema.definitions.Request,request,schema).length)throw Error("Closed compiler mount request required");
 const {image,mountPoint}=request as RequestV1,valid=(value:string)=>posix.isAbsolute(value)&&posix.normalize(value)===value&&!value.includes("\0"),distance=posix.relative(mountPoint,image);
 if(!valid(image)||!valid(mountPoint)||!distance||distance!==".."&&!distance.startsWith("../"))throw Error("Compiler backing must remain outside its mountpoint");
 const parent={id:"compiler",key:null,directory:posix.dirname(image),image,receipt:"",mountPoint,leaseResource:"compiler-mount-observation"},information=nativeImageInventoryV1(imagePlist),mapped=inventoryNativeImageShardMountsV1({parent,layouts:[],information,mountTable}),mount=parseNativeImageMountTableV1(mountTable).find(row=>row.mountPoint===mountPoint);
 const result:DarwinCompilerMountObservationV1=Object.freeze({version:1,image,mountPoint,imageDevice:mapped.parent.device,volumeDevice:mount?.source??""});
 if(validateJsonSchemaSubset(schema.definitions.Observation,result,schema).length)throw Error("Exact Darwin compiler mount device required");return result;
}

/** 📸️ Reads bounded system inventories under the issued caller and rejects changed physical entries. */
export async function readDarwinCompilerMountV1(request:unknown,invocation:ScriptInvocation,control:ResourceLeaseControl):Promise<DarwinCompilerMountObservationV1>{
 requireIssuedResourceControlInvocationV1(control,invocation);
 if(process.platform!=="darwin"||validateJsonSchemaSubset(schema.definitions.Request,request,schema).length)throw Error("Original Darwin compiler mount request required");
 const {image,mountPoint}=request as RequestV1,cwd=readNativeCallerAuthorityV1(readIssuedScriptProcessEnvelopeV1(invocation).capabilities).repositoryRoot;
 const identity=()=>{const file=lstatSync(image,{bigint:true}),root=lstatSync(mountPoint,{bigint:true}),parent=lstatSync(posix.dirname(mountPoint),{bigint:true});if(!file.isFile()||file.isSymbolicLink()||file.nlink!==1n||!root.isDirectory()||root.isSymbolicLink()||!parent.isDirectory()||parent.isSymbolicLink()||root.dev===parent.dev)throw Error("Original mounted compiler backing and directory required");return [file.dev,file.ino,root.dev,root.ino,parent.dev,parent.ino].join(":");};
 const original=identity(),options={control,output:{maximumBytes:4194304,maximumLines:65536}},capture=async()=>{const plist=await captureOwnedCommandV1("/usr/bin/hdiutil",["info","-plist"],cwd,options),mount=await captureOwnedCommandV1("/sbin/mount",[],cwd,options);return observeDarwinCompilerMountV1(request,plist,mount);};
 const first=await capture(),second=await capture();requireIssuedResourceControlInvocationV1(control,invocation);
 if(identity()!==original||JSON.stringify(first)!==JSON.stringify(second))throw Error("Original Darwin compiler mount changed during observation");return second;
}
