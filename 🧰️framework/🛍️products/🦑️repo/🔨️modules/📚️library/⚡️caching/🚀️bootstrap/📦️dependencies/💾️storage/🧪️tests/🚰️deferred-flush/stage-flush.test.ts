import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{createHash}from"node:crypto";
import{mkdtempSync,mkdirSync,readFileSync,rmSync}from"node:fs";
import{join}from"node:path";
import{loadProductFunctionsV1}from"../../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts";
import{takeArtifactRelativeNativeProfileV1,withArtifactRelativeDirectoryV1}from"../../../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📁️descriptor/🟦️.ts";
import{javascriptInstallSchemaV1 as installSchema}from"../../🧱️schemas/🟦️.ts";
import fixture from"./stage-flush.json"with{type:"json"};

test("fresh input staging retains native file and parent durability without duplicate flushes",async()=>{
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("Ticket output required");const root=mkdtempSync(join(output,"stage-flush-"));using database=new Database(":memory:");
 try{
  mkdirSync(join(root,"j"));let traversals=0,barrier:ReturnType<typeof takeArtifactRelativeNativeProfileV1>|undefined;const opened:typeof withArtifactRelativeDirectoryV1=(path,check,body)=>{if(++traversals===2)barrier=takeArtifactRelativeNativeProfileV1();return withArtifactRelativeDirectoryV1(path,check,body);};
  const {stageJavascriptDependencyDescriptorGroupV1}=await loadProductFunctionsV1(new URL("../../🟦️.ts",import.meta.url),["javascriptDependencyStoreWorkV1","withJavascriptDependencyProducedDirectoryV1","withJavascriptDependencyInputParentsV1","javascriptDependencyAnchorKeptV1","stageJavascriptDependencyDescriptorGroupV1","verifyJavascriptDependencyDescriptorGroupV1"],{installSchema,readNativeProtectedArtifactInputGroupV1:(value:unknown)=>value,withArtifactRelativeDirectoryV1:opened,createHash,join});
  const bytes=Buffer.from(fixture.payload),group={version:1,purpose:"stage-immutable-artifact-input-group",batches:[{version:1,purpose:"stage-fresh-immutable-artifact-inputs",roots:["j/"+fixture.generation],files:[{root:0,path:fixture.path,bytes:bytes.length,data:bytes.toString("base64"),sha256:createHash("sha256").update(bytes).digest("hex")}]}]},control={publish:async()=>{},yieldContinuation:async()=>{}};
  takeArtifactRelativeNativeProfileV1();const receipt=await stageJavascriptDependencyDescriptorGroupV1(root,group,control,()=>{});const actual=(process.platform==="win32"?barrier?.FlushFileBuffers:barrier?.fsyncSync)?.[0]??0;
  const oracle=database.query("select 4*?1+2*?2+?3 flushes").get(fixture.createdDirectories,fixture.files,fixture.rootFlushes)as{flushes:number};expect(traversals).toBe(2);expect(actual).toBe(oracle.flushes);expect(actual).toBe(fixture.expectedFlushes);expect(receipt.files.size).toBe(fixture.files);expect(readFileSync(join(root,"j",fixture.generation,fixture.path),"utf8")).toBe(fixture.payload);
 }finally{rmSync(root,{recursive:true,force:true});}
});
