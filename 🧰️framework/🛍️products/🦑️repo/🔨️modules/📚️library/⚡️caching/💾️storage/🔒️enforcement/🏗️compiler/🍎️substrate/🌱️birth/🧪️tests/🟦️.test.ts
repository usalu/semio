import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,join} from "node:path";
import ts from "typescript";
import {validateJsonSchemaSubset} from "../../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {nativeImageCommitmentAdmitV1,nativeImageCommitmentLayoutFitsV1,nativeImageCommitmentRequestCostBytesV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧮️commitment/🟦️.ts";
import {nativeImageHdiutilProgramV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🛠️hdiutil/🟦️.ts";
import {nativeImageSeededCreateArgumentsV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🤫️silence/🟦️.ts";
import {nativeImageGrowRetryV1,nativeImageSparseAdmissionBytesV1,nativeImageSparseGrowArgumentsV1,nativeImageSparseInitialBytesV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪶️sparse/🟦️.ts";
import substrate from "../../🧬️schema/🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import rows from "./🔣️.json" with {type:"json"};
import resume from "./resume.json" with {type:"json"};
import directoryCases from "./members.json" with {type:"json"};

const source=ts.createSourceFile("birth.ts",readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
const handlers=source.statements.filter(node=>ts.isFunctionDeclaration(node)&&node.name&&["birthDirectoryContainsOnlyV1","freshDirectory","readBacking","rustBirthBindingV1","requireDarwinRustBirthAuthorityV1","stageDarwinRustCompilerSubstrateBirthBodyV1","stageDarwinRustCompilerSubstrateBirthV1"].includes(node.name.text));
const authoritySource=ts.createSourceFile("authority.ts",readFileSync(new URL("../🎟️authority.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
const authority=authoritySource.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="requireDarwinRustBirthAuthorityV1");if(!authority)throw Error("Current Darwin birth authority required");
const script=ts.transpileModule([authority.getText(authoritySource),...handlers.map(node=>node.getText(source))].map(text=>text.replace(/^export /u,"")).join("\n"),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
const workspace=join(process.cwd(),"virtual"),leaseDirectory=join(workspace,"leases"),directory=join(workspace,".cache","b","r");
const invocation={},writer={},control={signal:new AbortController().signal};

function trial(row:typeof rows[number],emptyRoot=false){
 const maximumPhysicalBytes=row.gib*2**30,filesystemBytes=maximumPhysicalBytes-2**20;
 const physicalRoot=join(directory,"m");let rootIdentity=3n;
 const dir=(ino:bigint)=>({isDirectory:()=>true,isSymbolicLink:()=>false,dev:1n,ino});
 const ports={
  process:{platform:"darwin"},purpose:substrate.definitions.Protocol.const,DARWIN_RUST_COMPILER_PARTITION_V1:substrate.definitions.Protocol.const.partition,protocol:schema.definitions.Protocol.const,schema,validateJsonSchemaSubset,
  dirname,join,createHash,nativeImageCommitmentAdmitV1,nativeImageCommitmentLayoutFitsV1,nativeImageCommitmentRequestCostBytesV1,nativeImageHdiutilProgramV1,nativeImageSeededCreateArgumentsV1,nativeImageGrowRetryV1,nativeImageSparseAdmissionBytesV1,nativeImageSparseGrowArgumentsV1,nativeImageSparseInitialBytesV1,
  readIssuedScriptProcessEnvelopeV1:()=>({capabilities:{}}),readNativeCallerAuthorityV1:()=>({repositoryRoot:workspace,role:"build-orchestration",original:{arguments:["tools","setup","all"]}}),
  requireIssuedResourceControlInvocationV1:()=>{},requireIssuedResourceControlRefinementV1:()=>{},checkResourceLeaseControl:()=>{},
  isCompilerLaneDemandV1:(args:readonly string[])=>args.join(" ")==="dependencies sync --all",isToolsSetupAllV1:(args:readonly string[])=>args.join(" ")==="tools setup all",
  repositoryStrictStorageV1:()=>({directory,leaseDirectory,filesystemBytes,capacityBytes:maximumPhysicalBytes}),
  repositoryPartitionBaseDirectoryV1:()=>directory,repositoryLeaseDirectoryV1:()=>leaseDirectory,
  resourceLeasePathV1:(root:string,resource:string)=>root+"/"+resource,
  requireResourceLeaseWriterProofV1:(actual:unknown,binding:{directory:string;resource:string})=>{
   if(row.foreign||actual!==writer||binding.directory!==leaseDirectory||binding.resource!=="native-fixed-image:"+directory)throw Error("wrong Rust writer");
  },
  nativeDirectoryProtocolV1:()=>({root:"m"}),
  lstatSync:(path:string)=>row.published?dir(2n):emptyRoot?dir(path===physicalRoot?rootIdentity:2n):undefined,
  opendirSync:(path:string)=>{const entries=row.published?["image.json"]:path===physicalRoot?[]:["m"];return {readSync:()=>{const name=entries.shift();return name===undefined?null:{name};},closeSync:()=>{}};},
 };
 const birth=Function(...Object.keys(ports),script+"return stageDarwinRustCompilerSubstrateBirthV1;")(...Object.values(ports)) as (...args:unknown[])=>Promise<unknown>;
 const commands:{program:string;args:readonly string[]}[]=[];
 let receipt:{state:string}|undefined,backing:{identity:string;format:"UDRW";filesystemBytes:number;allocatedBytes:number}|undefined,accepted=0;
 const host={
  withReservation:async(request:{image:string;seed:string;commitmentBytes:number;minimumFreeBytes:number;filesystemBytes:number;initialBytes:number},_phase:unknown,run:(owner:unknown)=>Promise<unknown>)=>{
   accepted++;expect(request.commitmentBytes).toBe(nativeImageCommitmentRequestCostBytesV1(maximumPhysicalBytes));expect(request.filesystemBytes).toBe(filesystemBytes);
   expect(request.image).toBe(join(dirname(directory),".rust-substrate","fixed.dmg"));
   expect(request.minimumFreeBytes).toBe(nativeImageSparseAdmissionBytesV1(maximumPhysicalBytes));
   return run({control,check:()=>{},readReceipt:async()=>receipt,publish:async(old:typeof receipt,value:typeof receipt)=>{expect(old).toEqual(receipt);receipt=value;},
    funding:()=>({hostFreeBytes:row.funding==="free"?0:2**40,ceilingBytes:row.funding==="commitment"?0:2**40,committedBytes:0}),
    detachedBacking:async()=>backing,pause:async()=>{},
    run:async(program:string,args:readonly string[])=>{
     expect(receipt?.state).toBe(args[0]==="create"?"armed":"seeded");commands.push({program,args});
     backing={identity:"1:2",format:"UDRW",filesystemBytes:args[0]==="create"?request.initialBytes:filesystemBytes,allocatedBytes:2**20};
     if(row.cancel&&args[0]==="resize")throw Error("cancelled");
    }});
  },
 };
 return {run:()=>birth(invocation,control,writer,host),commands,receipt:()=>receipt,accepted:()=>accepted,
  substitute:()=>{if(backing)backing={...backing,identity:"1:3"};},
  truncate:()=>{if(backing&&receipt){backing={...backing,filesystemBytes:nativeImageSparseInitialBytesV1(filesystemBytes)};receipt={...receipt,...{backing}};}},
  replaceRoot:()=>{rootIdentity++;}};
}

test("fresh owner stages and safely resumes detached APFSX births within the admitted layout",async()=>{
 const db=new Database(":memory:");
 try{
  const oracle=db.query("SELECT CASE WHEN ?1 > 32 OR ?2 OR ?3 OR ?5 <> '' THEN 'none' WHEN ?4 THEN 'seeded' ELSE 'staged' END AS state");
  for(const row of rows){
   const t=trial(row);
   if(row.state==="staged")await t.run();else await expect(t.run(),row.id).rejects.toThrow();
   expect(t.receipt()?.state??"none",row.id).toBe(row.state);
   expect(oracle.get(row.gib,Number(row.foreign),Number(row.published),Number(row.cancel),row.funding??""),row.id).toEqual({state:row.state});
   expect(t.commands.length,row.id).toBe(row.commands);
   expect(t.accepted(),row.id).toBe(Number(row.commands>0||row.funding!==undefined));
   if(row.commands===0)continue;
   expect(t.commands[0]!.args).toContain("Case-sensitive APFS");
   expect(t.commands.flatMap(command=>command.args)).not.toContain("attach");
   await t.run();
   expect(t.receipt()?.state,row.id).toBe("staged");
   expect(t.commands.length,row.id).toBe(2);
   t.substitute();await expect(t.run(),row.id).rejects.toThrow("Original detached Rust substrate changed");
  }
 }finally{db.close();}
});

for(const row of resume)test(row.id,async()=>{
 const db=new Database(":memory:");
 try{
  const oracle=db.query("SELECT ?1='reservation' AND ?2='original' AS reuses");
  const t=trial({id:row.id,gib:16,foreign:false,published:false,cancel:false,commands:2,state:"staged"},true);
  await t.run();
  if(row.size==="seed")t.truncate();
  if(row.root==="replacement")t.replaceRoot();
  expect(oracle.get(row.size,row.root)).toEqual({reuses:Number(row.reuses)});
  if(row.reuses)await t.run();else await expect(t.run()).rejects.toThrow();
  expect(t.commands.length).toBe(2);
 }finally{db.close();}
});


test("directory census stays bounded and closes its handle",()=>{
 using db=new Database(":memory:");
 const oracle=db.query<{accepted:number},[string,string|null]>("SELECT NOT EXISTS(SELECT 1 FROM json_each(?1) WHERE ?2 IS NULL OR value<>?2) accepted");
 for(const row of directoryCases){
  let reads=0,closes=0;
  const check=Function("opendirSync",script+"return birthDirectoryContainsOnlyV1;")((_path:string,options:{bufferSize:number})=>{
   expect(options.bufferSize).toBe(1);
   return {readSync:()=>{const name=row.entries[reads++];return name===undefined?null:{name};},closeSync:()=>{closes++;}};
  });
  expect(check("/fixture",row.member??undefined)).toBe(Boolean(oracle.get(JSON.stringify(row.entries),row.member)!.accepted));
  expect(reads).toBe(row.maximumReads);
  expect(closes).toBe(1);
 }
});
