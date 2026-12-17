import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {appendFile,mkdir,mkdtemp,open,realpath,rm,stat,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {testScratchRootV1} from "../../../../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🏖️sandbox/🟦️.ts";
import {createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope} from "../../../../../../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import {acquireResourceLease,captureResourceLeaseWriterProofV1} from "../../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {nativeStorageSiblingDirectoryV1} from "../../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📍️sibling/🟦️.ts";
import {nativeStorageFundedChildChargeV1} from "../../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌱️birth/🟦️.ts";
import {encodeNativeStorageJournalLineV1,type NativeStorageAllocationV1} from "../../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📜️journal/🟦️.ts";
import {recoverNativeStorageReservationV1} from "../../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
import type {NativeStoragePortV1} from "../../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️port/🟦️.ts";
import {captureFundedDarwinSubstrateReceiptV1,DARWIN_RUST_SUBSTRATE_RECEIPT_V1 as purpose,selectFundedDarwinSubstrateV1} from "../🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import birth from "../../🧬️schema/🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import rows from "./🔣️.json" with {type:"json"};
import attachedCases from "./mounted-blocks.json" with {type:"json"};

test("issued sibling charge and exact native writer retain only the original detached receipt",async()=>{
 const scratch=process.env.SEMIO_DARWIN_RECEIPT_FIXTURE_DIR??testScratchRootV1("darwin-substrate-receipt");
 await mkdir(scratch,{recursive:true});
 const db=new Database(":memory:");
 try{
  const oracle=db.query("SELECT (?1=?2 AND ?3=?4 AND ?5=?6 AND ?7=?8 AND ?9=?10 AND ?11=?12 AND ?13='staged' AND ?14=?15 AND NOT ?16 AND ?17<=32*1024*1024*1024 AND ?18=?19 AND ?20=?21 AND ?22=?17+?23) AS accepted");
  for(const row of rows){
   expect(validateJsonSchemaSubset(schema.definitions.Fixture,row,schema),row.id).toEqual([]);
   const fixture=await realpath(await mkdtemp(join(scratch,"r")));
   let observed:Awaited<ReturnType<typeof captureFundedDarwinSubstrateReceiptV1>>|undefined,failed=false,failure:unknown;
   try{
    await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:darwin-substrate-receipt",maximumElapsedMilliseconds:20000},{},Date.now()),async invocation=>{
     const control=createIssuedResourceControlV1(invocation,"test:detached-receipt",15000),root=join(fixture,"p","m"),leaseDirectory=join(fixture,"l");
     const directory=nativeStorageSiblingDirectoryV1(join(fixture,"p"),"a".repeat(40)),id="1".repeat(32);
     const maximumPhysicalBytes=row.fault==="cap"?33*2**30:64*2**20,filesystemBytes=maximumPhysicalBytes-2**20;
     const bytes=nativeStorageFundedChildChargeV1({version:1,maximumPhysicalBytes,metadataBytes:purpose.metadataBytes});
     const parent=Object.freeze({identity:"funded-sandbox",root,maximumPhysicalBytes:2*maximumPhysicalBytes});
     const allocation:NativeStorageAllocationV1={id,owner:row.fault==="owner"?"foreign":purpose.owner,kind:"compiler-state",phase:"reserved",bytes,
      child:{version:1,allocation:id,parentIdentity:parent.identity,directory,filesystemBytes,maximumPhysicalBytes,policySha256:row.fault==="policy"?"f".repeat(64):purpose.policySha256}};
     const policy={version:1 as const,root,leaseDirectory,capacityBytes:parent.maximumPhysicalBytes,maximumWorkspaceBytes:bytes,maximumArtifactBytes:bytes};
     await Promise.all([root,leaseDirectory,directory].map(path=>mkdir(path,{recursive:true})));
     await writeFile(join(root,"storage-events.jsonl"),encodeNativeStorageJournalLineV1({type:"checkpoint",state:{version:1,sequence:1,allocations:[allocation]}},root));
     const port:NativeStoragePortV1={withOperation:async(issued,run)=>run(issued),withJournal:async(issued,run)=>run(issued),observe:async()=>parent,
      recheck:async backing=>{expect(backing.identity).toBe(parent.identity);},syncMetadata:async()=>{},retire:async()=>{throw Error("Read custody cannot retire");}};
     const reservation=await recoverNativeStorageReservationV1({policy,control,port,id});
     const intent="2".repeat(64),recordedIntent=row.fault==="receipt"?"3".repeat(64):intent,image=join(directory,"fixed.dmg");
     const file=await open(image,"wx");try{await file.writeFile(Buffer.alloc(64*1024,7));await file.sync();}finally{await file.close();}
     const backing=await stat(image,{bigint:true}),identity=backing.dev+":"+backing.ino,recordedIdentity=row.fault==="backing"?backing.dev+":"+(backing.ino+1n):identity;
     const state=row.fault==="unpublished"?"armed":"staged",birthReceipt={version:1,intent:recordedIntent,state,
      ...(state==="staged"?{backing:{identity:recordedIdentity,format:"UDRW",filesystemBytes,allocatedBytes:Number(backing.blocks*512n)}}:{})};
     expect(validateJsonSchemaSubset(birth.definitions.Receipt,birthReceipt,birth),row.id).toEqual([]);
     const alternate=row.fault==="alternate";
     if(alternate)await writeFile(join(directory,"fixed.dir"),"foreign backend");
     const resource="native-fixed-image:"+directory,writerResource=row.fault==="proof"?resource+"-other":resource;
     const lease=await acquireResourceLease({directory:leaseDirectory,resource:writerResource,mode:"exclusive",control,signal:control.signal});
     try{
      const writer=captureResourceLeaseWriterProofV1(lease,leaseDirectory,writerResource,control);
      const selected=row.fault==="foreign"?nativeStorageSiblingDirectoryV1(join(fixture,"p"),"b".repeat(40)):directory;
      const request={directory:selected,purpose:row.fault==="purpose"?"other-compiler":purpose.purpose};
      const witness={version:1,purpose:purpose.purpose,backend:row.fault==="cross-backend"?"directory-partition":purpose.backend,
       caseMode:purpose.caseMode,allocation:id,parentIdentity:row.fault==="parent"?"foreign-parent":parent.identity,policySha256:purpose.policySha256,
       totalChargeBytes:row.fault==="charge"?maximumPhysicalBytes:bytes};
      const selection=row.accepted?await selectFundedDarwinSubstrateV1(reservation,control,control,writer,request):witness;
      if(row.accepted)expect(selection).toEqual(witness);
      const recorded=JSON.stringify({selection,birth:birthReceipt})+"\n";
      await writeFile(join(directory,purpose.receipt),recorded);
      const expected=oracle.get(allocation.owner,purpose.owner,allocation.child!.policySha256,purpose.policySha256,selected,directory,writerResource,resource,recordedIntent,intent,recordedIdentity,identity,state,
       request.purpose,purpose.purpose,Number(alternate),maximumPhysicalBytes,witness.backend,purpose.backend,witness.parentIdentity,parent.identity,witness.totalChargeBytes,purpose.metadataBytes);
      expect(expected,row.id).toEqual({accepted:Number(row.accepted)});
      const recovered=await recoverNativeStorageReservationV1({policy,control,port,id});
      if(row.accepted)expect(recovered).not.toBe(reservation);
      observed=await captureFundedDarwinSubstrateReceiptV1(recovered,control,control,writer,{...request,intent});
      expect(observed.allocation).toBe(id);expect(observed.backingIdentity).toBe(identity);expect(observed.receiptSha256).toBe(new Bun.CryptoHasher("sha256").update(recorded).digest("hex"));
       if(row.accepted){
        await appendFile(image,Buffer.alloc(512*1024,23));
        const live=await stat(image,{bigint:true});
        expect(live.blocks).toBeGreaterThan(backing.blocks);
        const blockOracle=db.query("select ?1<=?3 and ?2<=?3 and (?4='mounted' or ?1=?2) accepted");
        for(const sample of attachedCases){
         const accepted=Boolean((blockOracle.get(Number(backing.blocks*512n),Number(live.blocks*512n),maximumPhysicalBytes,sample.attachment) as {accepted:number}).accepted);
         expect(accepted,sample.attachment).toBe(sample.accepted);
         if(accepted)expect(await captureFundedDarwinSubstrateReceiptV1(recovered,control,control,writer,{...request,intent},"mounted")).toEqual(observed);
        }
       }
     }finally{lease.release();}
    });
   }catch(error){failed=true;failure=error;}finally{await rm(fixture,{recursive:true,force:true});}
   if(row.accepted&&failed)throw failure;
   expect([Boolean(observed),failed],row.id).toEqual([row.accepted,!row.accepted]);
   if(!row.accepted){
    expect(failure,row.id).toBeInstanceOf(Error);
    const reason={owner:/Exact funded Darwin substrate receipt owner required/u,policy:/Exact funded Darwin substrate receipt owner required/u,
     foreign:/Exact funded Darwin substrate receipt owner required/u,proof:/writer|lease/iu,receipt:/Exact staged Darwin substrate receipt required/u,
     unpublished:/Exact staged Darwin substrate receipt required/u,backing:/Staged Darwin substrate backing identity changed/u,
     purpose:/Exact Darwin compiler child purpose required/u,alternate:/Conflicting Native directory backing/u,cap:/Darwin compiler child exceeds the physical birth cap/u,
     "cross-backend":/Exact recovered Darwin compiler child selection required/u,parent:/Exact recovered Darwin compiler child selection required/u,
     charge:/Exact recovered Darwin compiler child selection required/u}[row.fault];
    expect((failure as Error).message,row.id).toMatch(reason!);
   }
  }
 }finally{db.close();}
});
