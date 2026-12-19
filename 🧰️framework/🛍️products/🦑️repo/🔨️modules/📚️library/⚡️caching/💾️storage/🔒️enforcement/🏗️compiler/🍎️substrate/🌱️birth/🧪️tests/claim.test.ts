import {expect,test} from "bun:test";
import Ajv from "ajv";
import {requireFundedDarwinCompilerGeometryV1} from "../../📍️layout/🟦️.ts";
import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,readFileSync,rmSync} from "node:fs";
import {join} from "node:path";
import {tmpdir} from "node:os";
import ts from "typescript";
import {acceptResourceLeaseCleanupV1,acquireResourceLease,captureResourceLeaseWriterProofV1,checkResourceLeaseControl,requireAcceptedResourceLeaseRetainedBodyV1,requireResourceLeaseWriterProofV1,resourceLeasePathV1} from "@semio-tech/process/leases";
import {createIssuedResourceControlV1,createScriptProcessEnvelope,readIssuedScriptProcessEnvelopeV1,requireIssuedResourceControlInvocationV1,requireIssuedResourceControlRefinementV1,withAcceptedPhysicalCleanupV1,withScriptProcessEnvelope} from "@semio-tech/process/routing";
import fixture from "./claim.json";
import schema from "./claim.schema.json";

test("accepted staged claim binds the reservation, receipt, actual writers and cleanup lifetime",async()=>{
 const text=readFileSync(new URL("../🪪️claim.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("claim.ts",text,ts.ScriptTarget.Latest,true),names=["stagedSelection","requireFundedDarwinNativeBirthPreflightV1","requireFundedDarwinStagedNativeClaimV1","withFundedDarwinStagedNativeClaimV1"],nodes=names.map(name=>tree.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text===name));if(nodes.some(row=>!row))throw Error("Claim owner missing");
 const code=ts.transpileModule(nodes.map(row=>row!.getText(tree).replace(/^export /u,"")).join("\n")+";return {requireFundedDarwinNativeBirthPreflightV1,requireFundedDarwinStagedNativeClaimV1,withFundedDarwinStagedNativeClaimV1};",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,validate=new Ajv().compile(schema),db=new Database(":memory:");expect(validate(fixture)).toBe(true);
 try{for(const row of fixture){const events:string[]=[],claims=new WeakMap(),invocation={},control={},actual={},enrollment={},loan={},lease={},proof={},rust={},unit=2**20,original="/state/c/r",child={directory:"/state/sibling",filesystemBytes:64*unit,maximumPhysicalBytes:(row.fault==="geometry"?66:65)*unit},reservation={allocation:{child}},intent="a".repeat(64);let observed=0,held=true;
  const fail=(fault:string)=>{if(row.fault===fault)throw Error(fault);};
  const ports={claims,join,requireFundedDarwinCompilerGeometryV1,process:{platform:"darwin"},purpose:{platform:"darwin",resourcePrefix:"native-fixed-image:",purpose:"darwin-rust-compiler-substrate",allocationUnitBytes:unit},requireIssuedResourceControlInvocationV1:()=>{},requireIssuedResourceControlRefinementV1:()=>{},readIssuedScriptProcessEnvelopeV1:()=>({capabilities:{}}),readNativeCallerAuthorityV1:()=>{fail("authority");return {role:"build-orchestration",repositoryRoot:"/workspace",original:{arguments:["repo","tools","setup","all"]}};},isToolsSetupAllV1:()=>true,readNativeStorageReservationPolicyV1:()=>({leaseDirectory:"/leases"}),repositoryStrictStorageV1:()=>({leaseDirectory:row.fault==="declaration"?"/foreign-leases":"/leases",directory:original,filesystemBytes:96*2**30-unit,capacityBytes:96*2**30,declaredCapacityBytes:96*2**30,maximumWorkspaceBytes:row.fault==="small"?63*unit:4*unit,maximumArtifactBytes:unit}),resourceLeasePathV1:()=>"/lease",captureResourceLeaseWriterProofV1:(value:unknown)=>{expect(value).toBe(lease);fail("lease");return proof;},withAcceptedPhysicalCleanupV1:async(_control:unknown,request:any,run:Function)=>{events.push("accepted");expect(request).toMatchObject({kind:"native-image",resource:"native-fixed-image:/state/sibling"});try{return await run(enrollment,actual);}finally{held=false;events.push("closed");}},acceptResourceLeaseCleanupV1:()=>{fail("cleanup");events.push("loan");return loan;},projectFundedDarwinCompilerPlacementV1:async()=>({allocation:"allocation",mountPoint:"/state/sibling/m",compilerDirectory:"/state/sibling/m/r"}),checkResourceLeaseControl:()=>{if(!held)throw Error("closed");},requireResourceLeaseWriterProofV1:(value:unknown,binding:{resource:string})=>{if(value===rust){expect(binding.resource).toBe("native-fixed-image:"+original);fail("rust-writer");}},requireAcceptedResourceLeaseRetainedBodyV1:(value:unknown)=>expect(value).toBe(loan),captureFundedDarwinSubstrateReceiptV1:async()=>{fail("receipt");return {allocation:"allocation",backingIdentity:"1:2",receiptSha256:row.fault==="receipt-changed"&&++observed>1?"changed":"original"};}};
  const api=new Function(...Object.keys(ports),code)(...Object.values(ports));let accepted=true,token:unknown;try{await api.withFundedDarwinStagedNativeClaimV1(invocation,control,rust,reservation,control,lease,control,intent,async(value:unknown)=>{token=value;expect(await api.requireFundedDarwinStagedNativeClaimV1(value)).toMatchObject({image:"/state/sibling/fixed.dmg",mountPoint:"/state/sibling/m",compilerDirectory:"/state/sibling/m/r"});});}catch{accepted=false;}
  const oracle=db.query("select ?='none' accepted").get(row.fault) as {accepted:number};expect(accepted,row.fault).toBe(row.accepted);expect(accepted,row.fault).toBe(Boolean(oracle.accepted));if(token)await expect(api.requireFundedDarwinStagedNativeClaimV1(token)).rejects.toThrow();if(row.accepted){expect(events).toEqual(["accepted","loan","closed"]);held=true;await expect(api.requireFundedDarwinNativeBirthPreflightV1(invocation,control,rust,reservation,control,lease)).rejects.toThrow("Native funded staged adoption backend unavailable");}
 }}finally{db.close();}
});

test("the staged claim keeps the original writers until the accepted cleanup scope closes", async () => {
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"funded-claim-"));
 const leaseDirectory=join(root,"l"),original=join(root,"r"),sibling=join(root,"s"),unit=2**20;
 mkdirSync(leaseDirectory);
 try{
  const path=new URL("../🪪️claim.ts",import.meta.url),tree=ts.createSourceFile("claim.ts",readFileSync(path,"utf8"),ts.ScriptTarget.Latest,true);
  const names=["stagedSelection","requireFundedDarwinStagedNativeClaimV1","withFundedDarwinStagedNativeClaimV1"];
  const code=ts.transpileModule(names.map(name=>{
   const node=tree.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text===name);
   if(!node)throw Error("Claim owner missing");
   return node.getText(tree).replace(/^export /u,"");
  }).join("\n")+";return {requireFundedDarwinStagedNativeClaimV1,withFundedDarwinStagedNativeClaimV1};",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
  const events:string[]=[],ports={
   claims:new WeakMap(),join,process:{platform:"darwin"},purpose:{platform:"darwin",resourcePrefix:"native-fixed-image:",purpose:"darwin-rust-compiler-substrate",allocationUnitBytes:unit},
   requireFundedDarwinCompilerGeometryV1,readIssuedScriptProcessEnvelopeV1,requireIssuedResourceControlInvocationV1,requireIssuedResourceControlRefinementV1,
   readNativeCallerAuthorityV1:()=>({role:"build-orchestration",repositoryRoot:root,original:{arguments:["repo","tools","setup","all"]}}),
   isCompilerLaneDemandV1:(args:readonly string[])=>args.join(" ")==="dependencies sync --all",isToolsSetupAllV1:()=>true,readNativeStorageReservationPolicyV1:()=>({leaseDirectory}),
   repositoryStrictStorageV1:()=>({leaseDirectory,directory:original,capacityBytes:96*2**30,maximumWorkspaceBytes:4*unit,maximumArtifactBytes:unit}),
   captureResourceLeaseWriterProofV1,checkResourceLeaseControl,requireAcceptedResourceLeaseRetainedBodyV1,requireResourceLeaseWriterProofV1,resourceLeasePathV1,
   withAcceptedPhysicalCleanupV1:async(...args:Parameters<typeof withAcceptedPhysicalCleanupV1>)=>{
    events.push("cleanup");
    try{return await withAcceptedPhysicalCleanupV1(...args);}finally{events.push("closed");}
   },
   acceptResourceLeaseCleanupV1:(...args:Parameters<typeof acceptResourceLeaseCleanupV1>)=>{
    events.push("retained");return acceptResourceLeaseCleanupV1(...args);
   },
   projectFundedDarwinCompilerPlacementV1:async()=>({allocation:"allocation",mountPoint:join(sibling,"m"),compilerDirectory:join(sibling,"m","r")}),
   captureFundedDarwinSubstrateReceiptV1:async()=>{events.push("receipt");return {allocation:"allocation",backingIdentity:"1:2",receiptSha256:"original"};},
  };
  const api=new Function(...Object.keys(ports),code)(...Object.values(ports));
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:funded-native-claim",maximumElapsedMilliseconds:30000},{},Date.now()),async invocation=>{
   const control=createIssuedResourceControlV1(invocation,"test:funded-native-claim",25000);
   const resource=`native-fixed-image:${sibling}`,rustResource=`native-fixed-image:${original}`;
   const writer=await acquireResourceLease({directory:leaseDirectory,resource:rustResource,mode:"exclusive",control,signal:control.signal});
   try{
    const child=await acquireResourceLease({directory:leaseDirectory,resource,mode:"exclusive",control,signal:control.signal});
    try{
     const rust=captureResourceLeaseWriterProofV1(writer,leaseDirectory,rustResource,control);
     const reservation={allocation:{child:{directory:sibling,filesystemBytes:64*unit,maximumPhysicalBytes:65*unit}}};
     let borrowed:unknown;
     await api.withFundedDarwinStagedNativeClaimV1(invocation,control,rust,reservation,control,child,control,"a".repeat(64),async(claim:unknown)=>{
      borrowed=claim;events.push("body");
      expect(await api.requireFundedDarwinStagedNativeClaimV1(claim)).toMatchObject({mountPoint:join(sibling,"m"),allocation:"allocation"});
     });
     expect(borrowed).toBeDefined();
     await expect(api.requireFundedDarwinStagedNativeClaimV1(borrowed)).rejects.toThrow("Live accepted staged Native claim required");
     expect(events).toEqual(["cleanup","retained","receipt","body","receipt","receipt","closed"]);
    }finally{child.release();}
   }finally{writer.release();}
  });
 }finally{rmSync(root,{recursive:true,force:true});}
});
