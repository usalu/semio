import {hermeticScratchRootV1} from "../../../../../../🧪️testing/🧰️toolchain/🧼️hermetic/🟦️.ts";
import{test,expect}from"bun:test";
import{loadProductFunctionsV1}from"../../../../../../🧪️testing/🧩️extracted-function/🟦️.ts";
import Ajv from"ajv";
import{Database}from"bun:sqlite";
import{createHash}from"node:crypto";
import{existsSync,symlinkSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,renameSync,rmSync,writeFileSync}from"node:fs";
import{join,dirname,resolve}from"node:path";
import corpus from"./🔣️.json";
import schema from"../../🧬️schema/🔣️.json";
import{nativeStorageBackendOfDirectoryV1}from"../../../🔌️backends/📋️contract/🟦️.ts";
import{nativeFixedPartitionVerdictV1}from"../../🌱️birth/🟦️.ts";
import{allocateNativeDirectoryV1,nativeDirectoryProtocolV1,readNativeDirectoryAnchorFileV1}from"../../../📁️directory/🟦️.ts";

const protocol=nativeDirectoryProtocolV1();
test("unpublished fixed birth recovery preserves exact generations and refuses every ambiguous envelope",async()=>{
 const artifacts=hermeticScratchRootV1("native-build");if(!artifacts)throw Error("Explicit birth test artifact directory required");const validate=new Ajv({strict:true}).compile(schema.definitions.UnpublishedBirthCase),db=new Database(":memory:");
 try{for(const row of corpus.cases){expect(validate(row)).toBe(true);const oracle=db.query("SELECT ?1 IN ('none','mount-payload','swap-pending','swap-pending-attached') AS retained").get(row.fault)as{retained:number};expect(Boolean(oracle.retained)).toBe(row.retained);
  const parent=mkdtempSync(join(resolve(artifacts),"birth-")),directory=join(parent,"l"),image=join(directory,protocol.anchor),root=join(directory,"m");mkdirSync(directory);mkdirSync(root);allocateNativeDirectoryV1({directory,filesystemBytes:33554432,maximumPhysicalBytes:34603008},()=>true);const payload=readFileSync(image);
  if(row.fault==="foreign-backing")writeFileSync(join(directory,"fixed.dmg"),"foreign");if(row.fault==="mount-payload")writeFileSync(join(root,"payload"),"retain");if(row.fault==="mount-link")symlinkSync(parent,join(root,"link"));if(row.fault==="foreign-entry")writeFileSync(join(directory,"unknown"),"retain");
  let associated=0,renames=0,recovered=0,detached=0,pending=row.fault==="swap-pending"||row.fault==="swap-pending-attached";const stamp=(path:string)=>{const value=lstatSync(path,{bigint:true});return[value.dev,value.ino,value.size,value.mode].join(":");},before=stamp(directory),destination=join(parent,schema.definitions.UnpublishedBirthRetention.const.retainedPrefix+createHash("sha256").update(directory+"\0"+before).digest("hex").slice(0,24));if(row.fault==="collision")mkdirSync(destination);
  const bindings={schema,nativeStorageBackendOfDirectoryV1,directoryProtocol:protocol,process,Object,Error,JSON,String,Buffer,createHash,join,dirname,existsSync,lstatSync,fixedStamp:stamp,requireMaterializedPathV1:(path:string)=>path,checkResourceLeaseControl:()=>{},requireResourceLeaseWriterProofV1:()=>{if(row.fault==="writer")throw Error("Writer refused");},captureResourceLeaseWriterProofV1:()=>({}),resourceLeasePathV1:()=>"lease",requireAcceptedPhysicalCleanupDescendantV1:()=>{},readAcceptedPhysicalCleanupV1:()=>({kind:"native-image",resource:"native-fixed-image:"+directory}),requireNativeImagePublicationSettledV1:()=>{},nativeImageRootV1:()=>root,nativeImageDirectoryNamesV1:(path:string,maximum:number)=>{const names=readdirSync(path);if(names.length>maximum)throw Error("Envelope bound");return names;},nativeDirectorySwapPendingV1:()=>pending,recoverNativeDirectoryV1:()=>{recovered++;pending=false;},observeNativeDirectoryStateV1:()=>row.fault==="swap-pending-attached"&&detached===0?"attached":"inactive",deactivateNativeDirectoryV1:()=>{detached++;},readNativeDirectoryAnchorFileV1,nativeFixedPartitionVerdictV1,sayNativeBuildV1:()=>{},renameSync:(from:string,to:string)=>{renames++;renameSync(from,to);},syncNativeCleanupDirectoryV1:async()=>{}};
  const retain=(await loadProductFunctionsV1(new URL("../../🟦️.ts",import.meta.url),["retainFixedUnpublishedBirthV1"],bindings)).retainFixedUnpublishedBirthV1,options={directory,leaseDirectory:join(parent,"leases"),filesystemBytes:33554432,maximumPhysicalBytes:34603008,control:{}},receiver={options,guard:{},stage:"writer",...(row.fault==="child"?{parent:{}}:{})},platform={filename:protocol.anchor,members:[protocol.anchor,protocol.volume,protocol.root],inactive:async()=>{associated++;if(row.fault==="associated")throw Error("Associated");if(row.fault==="changed-backing")writeFileSync(image,"changed generation");if(row.fault==="changed-parent"){renameSync(parent,parent+"-old");mkdirSync(parent);}}};
  let retained=false;try{retained=await retain(options,platform,receiver,{},{});}catch{}if(row.fault==="changed-parent"){rmSync(parent,{recursive:true});renameSync(parent+"-old",parent);}
  expect(retained).toBe(row.retained);expect(renames).toBe(Number(row.retained));expect(readFileSync(join(row.retained?destination:directory,protocol.anchor)).equals(row.fault==="changed-backing"?Buffer.from("changed generation"):payload)).toBe(true);
  if(row.fault==="mount-payload"){const quarantined=readdirSync(parent).filter(name=>name.startsWith("l-stranded-"));expect(quarantined.length).toBe(1);expect(readFileSync(join(parent,quarantined[0]!,"payload"),"utf8")).toBe("retain");expect(readdirSync(join(destination,"m"))).toEqual([]);}
  if(row.fault==="mount-link"){expect(lstatSync(join(root,"link")).isSymbolicLink()).toBe(true);expect(readdirSync(parent).some(name=>name.includes("stranded"))).toBe(false);}
  if(row.retained){expect(existsSync(directory)).toBe(false);expect(associated).toBe(1);expect(recovered).toBe(Number(pending||row.fault.startsWith("swap")));expect(detached).toBe(row.fault==="swap-pending-attached"?1:0);}
  rmSync(parent,{recursive:true,force:true});}}
 finally{db.close();}
});
