import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,isAbsolute,join,relative,sep} from "node:path";
import ts from "typescript";
import Ajv from "ajv";
import {validateJsonSchemaSubset} from "../../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {nativeImageCommitmentAdmitV1,nativeImageCommitmentLayoutFitsV1,nativeImageCommitmentRequestCostBytesV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧮️commitment/🟦️.ts";
import {nativeImageHdiutilProgramV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🛠️hdiutil/🟦️.ts";
import {nativeImageSeededCreateArgumentsV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🤫️silence/🟦️.ts";
import {nativeImageGrowRetryV1,nativeImageSparseAdmissionBytesV1,nativeImageSparseGrowArgumentsV1,nativeImageSparseInitialBytesV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪶️sparse/🟦️.ts";
import {nativeStorageSiblingDirectoryV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📍️sibling/🟦️.ts";
import {requireDarwinFundedCompilerLayoutV1} from "../../📍️layout/🟦️.ts";
import substrate from "../../🧬️schema/🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fundedReceiptSchema from "../🧾️receipt/🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️funded.json" with {type:"json"};
import fixtureSchema from "./🔣️funded.schema.json" with {type:"json"};

const source=ts.createSourceFile("birth.ts",readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
const authoritySource=ts.createSourceFile("authority.ts",readFileSync(new URL("../🎟️authority.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
const handlers=[...source.statements,...authoritySource.statements].filter(node=>ts.isFunctionDeclaration(node)&&node.name&&
 ["containsBirthPathV1","birthDirectoryContainsOnlyV1","readBacking","rustBirthBindingV1","requireDarwinRustBirthAuthorityV1","stageDarwinRustCompilerSubstrateBirthBodyV1","stageFundedDarwinRustCompilerSubstrateBirthV1"].includes(node.name.text));
const script=ts.transpileModule(handlers.map(node=>node.getText(node.getSourceFile()).replace(/^export /u,"")).join("\n"),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
const gib=2**30,unit=2**20,workspace="/workspace",rust="/state/compiler-volume/r",leaseDirectory="/leases",allocation="a".repeat(32);
const invocation={},control={signal:new AbortController().signal},issuance={},rustWriter={},writer={};
const {Protocol:{const:protocol}}=schema.definitions,purpose=substrate.definitions.Protocol.const;
const receiptName=fundedReceiptSchema.definitions.Protocol.const.receipt;

test("funded and original writers hold the exact child geometry through the shared detached birth",async()=>{
 using db=new Database(":memory:");
 const oracle=db.query<{accepted:number},[number,string]>("SELECT ?1 BETWEEN 1 AND 32 AND ?2='none' accepted");
 const validate=new Ajv({strict:true}).compile(fixtureSchema);
 for(const row of fixture){
  expect(validate(row),row.id).toBe(true);
  expect(handlers).toHaveLength(7);
  const maximumPhysicalBytes=row.gib*gib,filesystemBytes=maximumPhysicalBytes-(row.fault==="geometry"?2:1)*unit;
  const slot=row.fault==="overlap"?"/state/compiler-volume/hidden":nativeStorageSiblingDirectoryV1("/state/p","f".repeat(40));
  const selection=Object.freeze({version:1,purpose:purpose.purpose,backend:"darwin-compiler-apfsx",caseMode:"sensitive",
   allocation,parentIdentity:"parent",policySha256:"b".repeat(64),totalChargeBytes:maximumPhysicalBytes+unit});
  const reservation={backing:{root:"/state/p/m"},allocation:{child:{directory:slot,filesystemBytes,maximumPhysicalBytes}}};
  const events:string[]=[],writes:(readonly string[])[]=[],checked=new Set<string>();
  let live=false,changed=false,proof:undefined|{selection:typeof selection;birth:{intent:string;state:string}},backing:undefined|{identity:string;format:"UDRW";filesystemBytes:number;allocatedBytes:number};
  const fail=(fault:string)=>{if(row.fault===fault)throw Error(fault);};
  const dir=(ino:bigint)=>({isDirectory:()=>true,isSymbolicLink:()=>false,dev:1n,ino});
  const ports={
   process:{platform:"darwin"},purpose,DARWIN_RUST_COMPILER_PARTITION_V1:purpose.partition,protocol,schema,fundedReceiptSchema,validateJsonSchemaSubset,
   dirname,join,relative,isAbsolute,sep,createHash,nativeImageCommitmentAdmitV1,nativeImageCommitmentLayoutFitsV1,nativeImageCommitmentRequestCostBytesV1,
   nativeImageHdiutilProgramV1,nativeImageSeededCreateArgumentsV1,nativeImageGrowRetryV1,nativeImageSparseAdmissionBytesV1,nativeImageSparseGrowArgumentsV1,nativeImageSparseInitialBytesV1,
   NATIVE_STORAGE_SIBLING_V1:{mountDirectory:"m"},DARWIN_RUST_SUBSTRATE_RECEIPT_V1:{receipt:receiptName},
   requireDarwinFundedCompilerLayoutV1,lstatSync:(path:string)=>path===join(slot,"m")?dir(5n):path===slot?dir(changed?4n:3n):dir(2n),opendirSync:()=>({readSync:()=>null,closeSync:()=>{}}),
   requireIssuedResourceControlInvocationV1:()=>{},requireIssuedResourceControlRefinementV1:()=>{},checkResourceLeaseControl:()=>{},
   readIssuedScriptProcessEnvelopeV1:()=>({capabilities:{}}),readNativeCallerAuthorityV1:()=>({role:"build-orchestration",original:{arguments:["tools","setup","all"]},repositoryRoot:workspace}),
   isCompilerLaneDemandV1:(args:readonly string[])=>args.join(" ")==="dependencies sync --all",isToolsSetupAllV1:(args:readonly string[])=>args.join(" ")==="tools setup all",
   repositoryPartitionBaseDirectoryV1:()=>rust,repositoryLeaseDirectoryV1:()=>leaseDirectory,
   repositoryStrictStorageV1:()=>{throw Error("Funded birth cannot read the authored 96 GiB default");},
   readNativeStorageReservationPolicyV1:(owner:unknown,token:unknown)=>{expect(owner).toBe(reservation);expect(token).toBe(issuance);return {leaseDirectory:row.fault==="lease"?"/other":leaseDirectory};},
   resourceLeasePathV1:(root:string,resource:string)=>root+"/"+resource,
   requireResourceLeaseWriterProofV1:(actual:unknown,binding:{directory:string;resource:string})=>{
    if(binding.resource===purpose.resourcePrefix+rust){expect(actual).toBe(rustWriter);checked.add("rust");fail("rust-writer");}
    else{expect(actual).toBe(writer);expect(binding.resource).toBe(purpose.resourcePrefix+slot);checked.add("sibling");fail("sibling-writer");}
    expect(binding.directory).toBe(leaseDirectory);
   },
   selectFundedDarwinSubstrateV1:async()=>{expect(checked).toEqual(new Set(["rust","sibling"]));events.push("select");fail("selection");return selection;},
   withNativeStorageReadCustodyV1:async(_reservation:unknown,_control:unknown,count:number,body:(check:()=>Promise<void>)=>Promise<unknown>)=>{
    expect(count).toBe(2);live=true;
    try{return await body(async()=>{events.push("recheck");fail("custody");});}finally{live=false;}
   },
   captureFundedDarwinSubstrateReceiptV1:async(_r:unknown,_i:unknown,_c:unknown,_w:unknown,request:{directory:string;intent:string})=>{
    expect(live).toBe(false);expect(request.directory).toBe(slot);expect(request.intent).toBe(proof?.birth.intent);
    expect(proof?.selection).toEqual(selection);expect(proof?.birth.state).toBe("staged");events.push("capture");fail("receipt");
    return {allocation,backingIdentity:backing?.identity,receiptSha256:"c".repeat(64)};
   },
  };
  const host={withReservation:async(request:{image:string;seed:string;receipt:string;filesystemBytes:number;initialBytes:number;maximumPhysicalBytes:number;commitmentBytes:number;minimumFreeBytes:number},_phase:unknown,body:(owner:unknown)=>Promise<unknown>)=>{
   expect(live).toBe(true);expect(checked).toEqual(new Set(["rust","sibling"]));events.push("stage");fail("stage");
   expect(request.image).toBe(join(slot,"fixed.dmg"));expect(request.seed).toBe(join(slot,"seed"));expect(request.receipt).toBe(join(slot,receiptName));
   expect(request.filesystemBytes).toBe(filesystemBytes);expect(request.maximumPhysicalBytes).toBe(maximumPhysicalBytes);
   expect(request.commitmentBytes).toBe(nativeImageCommitmentRequestCostBytesV1(maximumPhysicalBytes));
   expect(request.minimumFreeBytes).toBe(nativeImageSparseAdmissionBytesV1(maximumPhysicalBytes));
   return body({control,check:()=>{expect(live).toBe(true);},readReceipt:async()=>proof,
    publish:async(old:typeof proof,value:NonNullable<typeof proof>)=>{expect(old).toEqual(proof);expect(value.selection).toEqual(selection);
     proof=row.fault==="envelope"?{...value,selection:{...selection,parentIdentity:"another parent"}}:value;},
    funding:()=>({hostFreeBytes:2**40,ceilingBytes:2**40,committedBytes:0}),
    detachedBacking:async()=>backing,pause:async()=>{},
    run:async(_program:string,args:readonly string[])=>{
     writes.push(args);expect(proof?.birth.state).toBe(args[0]==="create"?"armed":"seeded");
     backing={identity:"1:2",format:"UDRW",filesystemBytes:args[0]==="create"?request.initialBytes:filesystemBytes,allocatedBytes:unit};
     if(row.fault==="movement")changed=true;
    }});
  }};
  const run=Function(...Object.keys(ports),script+"return stageFundedDarwinRustCompilerSubstrateBirthV1;")(...Object.values(ports));
  let accepted=true;
  try{const result=await run(invocation,control,rustWriter,reservation,issuance,writer,host);expect(result.observation.allocation).toBe(allocation);}
  catch(error){if(row.accepted)throw error;accepted=false;}
  expect(accepted,row.id).toBe(row.accepted);
  expect(accepted,row.id).toBe(Boolean(oracle.get(row.gib,row.fault)!.accepted));
  expect(writes.flat()).not.toContain("attach");
  if(accepted){
   expect(events).toEqual(["select","recheck","stage","recheck","capture"]);
   expect(writes[0]).toContain("Case-sensitive APFS");
   const before=writes.length;
   await run(invocation,control,rustWriter,reservation,issuance,writer,host);
   expect(writes).toHaveLength(before);
  }
  if(["geometry","overlap","lease","rust-writer","sibling-writer","selection","custody","cap"].includes(row.fault))expect(events).not.toContain("stage");
 }
});

test("funded cache store retains the exact staged lifecycle",async()=>{
 const source=ts.createSourceFile("store.ts",readFileSync(new URL("../../../../📦️budget/📥️opening/🏪️store/🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
 const handler=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="withRepositoryCacheStoreFundedChildStorageV1")!;
 expect(handler).toBeDefined();
 const js=ts.transpileModule(handler.getText(source).replace(/^export /u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const image={},store={image,invocation,control},owner={store,kind:"reader",partition:true},frame={},issued={};
 const events:string[]=[],lifecycle={stage:()=>events.push("stage"),verifyMounted:()=>events.push("verify")};
 const enter=(_frame:unknown,_control:unknown,run:(actual:unknown)=>unknown)=>run(issued);
 const open=(held:unknown,options:{control:unknown},funding:{invocation:unknown},consume:()=>void,phases:typeof lifecycle)=>{
  expect(held).toBe(image);expect(options.control).toBe(issued);expect(funding.invocation).toBe(invocation);expect(phases).toBe(lifecycle);
  phases.stage();phases.verifyMounted();consume();
 };
 const run=Function("issuedStores","requireOwner","requireIssuedResourceControlInvocationV1","requireIssuedResourceControlRefinementV1","consumerFrames","retainedFrame","enrollConsumer","withRepositoryCachePartitionFundedChildStorageV1",js+"return withRepositoryCacheStoreFundedChildStorageV1;")(
  new Map([[store,owner]]),()=>{},()=>{},()=>{},{getStore:()=>frame},()=>true,enter,open);
 await run(store,{control},{invocation},()=>events.push("use"),lifecycle);
 expect(events).toEqual(["stage","verify","use"]);
});


test("funded partition forwards the same lifecycle to the platform owner",async()=>{
 const source=ts.createSourceFile("opening.ts",readFileSync(new URL("../../../../📦️budget/📥️opening/🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),handler=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="withRepositoryCachePartitionFundedChildStorageV1");
 expect(handler).toBeDefined();const js=ts.transpileModule(handler!.getText(source).replace(/^export /u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const partition={},image={},outer={},actual={},funding={},lifecycle={},body=async()=>{};
 const run=Function("withRepositoryPartitionOperationV1","withNativePlatformFundedChildStorageV1",js+"return withRepositoryCachePartitionFundedChildStorageV1;")((held:unknown,control:unknown,consume:(image:unknown,control:unknown)=>unknown)=>{expect(held).toBe(partition);expect(control).toBe(outer);return consume(image,actual);},(held:unknown,options:{control:unknown},funded:unknown,consume:unknown,phases:unknown)=>{expect(held).toBe(image);expect(options.control).toBe(actual);expect(funded).toBe(funding);expect(consume).toBe(body);expect(phases).toBe(lifecycle);});
 await run(partition,{control:outer},funding,body,lifecycle);
});
