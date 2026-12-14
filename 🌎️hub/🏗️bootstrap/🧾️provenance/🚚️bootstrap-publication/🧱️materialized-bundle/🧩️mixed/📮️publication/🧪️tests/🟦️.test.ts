import {expect,test} from "bun:test";
import {createHash,randomBytes} from "node:crypto";
import {existsSync,lstatSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve,sep} from "node:path";
import ts from "typescript";
import {createTrustedCatalogProvenanceDirectoryV1,trustedCatalogByteClaimV1} from "../../../../../🟦️.ts";
import {trustedBootstrapFileObservationControlV1,trustedBootstrapFsyncDirectory} from "../../../../../🗃️bootstrap-bundle/🟦️.ts";
import {trustedBootstrapReadCurrentPointer} from "../../../../🔄️rotation-and-current-pointer/🟦️.ts";
import {trustedPublicationChildReceipt} from "../../../../📮️receipts-and-publication-child/🟦️.ts";
import {carryMeasuredFileV1} from "../../📦️staging/🟦️.ts";

const digest=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");

test("private mixed publication preserves the exact cut and leaves an earlier current in place",async()=>{
 const scratch=process.env.SEMIO_TEST_SCRATCH;
 if(!scratch)throw Error("SEMIO_TEST_SCRATCH required inside the active ticket");
 const root=mkdtempSync(resolve(scratch)+sep),source=join(root,"p"),dataRoot=join(root,"h"),diagnosticsRoot=join(root,"d");
 const profileId="local-stdio-stdio-pdf-open-v1",generationId="a".repeat(64),sourceCutDigest="b".repeat(64);
 const input=Buffer.from('{"schemaVersion":5}\n'),bundleSha256=digest(input);
 const candidate={root:source,bundleSha256,profileId,generationId,sourceCutDigest},pointerPath=join(dataRoot,"trusted-catalog","current.json");
 for(const folder of [source,dataRoot,diagnosticsRoot,join(source,"packages")])mkdirSync(folder);
 writeFileSync(join(source,"trusted-catalog.json"),input);
 writeFileSync(join(source,"packages","proof"),"verified leaf");
 const context={dataRoot,diagnosticsRoot,binaryPath:join(root,"owned-bin"),environment:{}};
 const control={signal:new AbortController().signal};
 let publishCalls=0,held=false;
 const ast=ts.createSourceFile("publication.ts",readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
 const code=ts.transpileModule(ast.statements.filter(node=>!ts.isImportDeclaration(node)).map(node=>node.getText().replace(/^export /u,"")).join("\n"),{compilerOptions:{target:ts.ScriptTarget.ESNext}}).outputText;
 const ports={
  randomBytes,lstatSync,mkdirSync,mkdtempSync,readdirSync,rmSync,join,carryMeasuredFileV1,createTrustedCatalogProvenanceDirectoryV1,trustedCatalogByteClaimV1,trustedBootstrapFileObservationControlV1,trustedBootstrapFsyncDirectory,trustedBootstrapReadCurrentPointer,trustedPublicationChildReceipt,DOCUMENT_EXECUTION_TARGET_COMPONENT_MAX_BYTES:1073741824,TRUSTED_CATALOG_READINESS_STALL_BOUND_MS:1000,checkResourceLeaseControl:()=>1e4,
  withLocalHubHostTaskV1:async(_:unknown,__:unknown,fn:Function)=>fn(context),
  withRetainedMixedCatalogCandidateV1:async(_:unknown,__:unknown,selected:unknown,groups:unknown,fn:Function)=>{
   expect([selected,groups]).toEqual([["selected"],["stdio-pdf"]]);
   held=true;
   try{return await fn(candidate,control);}finally{held=false;}
  },
  runTrustedPublicationChild:async(binary:string,args:string[],input:Uint8Array,root:string)=>{
   publishCalls++;
   expect([binary,args,root,held]).toEqual([context.binaryPath,["trusted-catalog","publish"],dataRoot,true]);
   const command=JSON.parse(new TextDecoder().decode(input));
   expect([command.schema,command.expectedCurrentSha256,command.sourceCutDigest]).toEqual(["semio.hub.trusted-catalog-publication/v1",null,sourceCutDigest]);
   const pointer={profileId,generationId,bundleSha256,publicationRevision:"1",sourceCutDigest},pointerBytes=Buffer.from(JSON.stringify(pointer)+"\n");
   expect(readFileSync(join(dataRoot,"trusted-catalog","generations",generationId,"packages","proof"),"utf8")).toBe("verified leaf");
   writeFileSync(pointerPath,pointerBytes,{flag:"wx"});
   const receipt={schema:"semio.hub.trusted-catalog-publication-receipt/v1",requestId:command.requestId,profileId,generationId,bundleSha256,publicationRevision:"1",currentSha256:digest(pointerBytes),outcome:"durable"};
   return {bytes:Buffer.from(JSON.stringify(receipt)+"\n"),status:0,signal:null,failed:""};
  },
 };
 const run=new Function(...Object.keys(ports),code+";return withPublishedRetainedMixedCatalogV1;")(...Object.values(ports));
 try{
  await run({},control,["selected"],["stdio-pdf"],async(published:{bundlePath:string;sourceCutDigest:string},actual:unknown)=>{
   expect(published.sourceCutDigest).toBe(sourceCutDigest);
   expect(digest(readFileSync(published.bundlePath))).toBe(bundleSha256);
   expect([held,actual]).toEqual([true,control]);
  });
  const first=readFileSync(pointerPath);
  await expect(run({},control,["selected"],["stdio-pdf"],async()=>{})).rejects.toThrow("fresh isolated Hub");
  expect(publishCalls).toBe(1);
  expect(readFileSync(pointerPath)).toEqual(first);
  expect(existsSync(source)).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});
