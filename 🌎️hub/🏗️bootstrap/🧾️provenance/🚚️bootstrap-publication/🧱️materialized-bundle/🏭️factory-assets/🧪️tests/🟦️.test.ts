import {expect,test} from "bun:test";
import Ajv from "ajv";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {basename,dirname,isAbsolute,join,relative,sep} from "node:path";
import ts from "typescript";
import {blake3Hex} from "@semio-tech/framework-hash";
import {observePhysicalFileV1,readPhysicalFileV1} from "@semio-tech/framework-filesystem/observation";
import {trustedBootstrapBrowserActorV1} from "../../../../🧮️bootstrap-claims/🟦️.ts";
import {trustedBootstrapFsyncDirectory,trustedBootstrapWriteNew,trustedBootstrapFileObservationControlV1} from "../../../../🗃️bootstrap-bundle/🟦️.ts";
import {createTrustedCatalogProvenanceDirectoryV1,trustedCatalogByteClaimV1} from "../../../../🟦️.ts";
import {canonicalPhaseJsonV1} from "../../../../♻️phase-receipts/🟦️.ts";
import {observeTrustedReleaseGroupTransportV1} from "../../../../../../🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️group-transport/🟦️.ts";
import {trustedReleaseGroupOwnerDigestV1} from "../../../../../../🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️group-transport/🔏️owner/🟦️.ts";
import {trustedReleaseGroupDurableOwnerDigestV1} from "../../../../../../🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️group-transport/🔏️owner/🏠️durable/🟦️.ts";
import transportSchema from "../../../../../../🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️group-transport/🔣️.json" with {type:"json"};
import rosterFixture from "../../../../../../🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️factory-roster/🧪️tests/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import {realpathSync} from "node:fs";
const bytes=(text:string)=>new TextEncoder().encode(text);
const sha256=(data:Uint8Array)=>createHash("sha256").update(data).digest("hex");

test("factory asset staging binds every observed release member and cleans failed stages",async()=>{
 const oracle=new Ajv().compile(transportSchema);
 const text=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("factory.ts",text,ts.ScriptTarget.Latest,true);
 const names=["checkPrivateFactoryStageV1","withTrustedFactoryAssetsV1"],functions=tree.statements.filter(node=>ts.isFunctionDeclaration(node)&&node.name&&names.includes(node.name.text));
 const code=ts.transpileModule(functions.map(node=>node.getText(tree)).join("\n"),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext}}).outputText.replaceAll("export ","");
 for(const scenario of fixture.cases){
  const root=mkdtempSync(join(process.env.SEMIO_TEST_SCRATCH??tmpdir(),"a-"));
  const stageRoot=join(root,"s"),observationRoot=join(root,"o"),phase={signal:new AbortController().signal};
  try{
   mkdirSync(stageRoot);mkdirSync(observationRoot);
   const group=structuredClone(rosterFixture.group),references=new Map<string,(typeof group.members)[number]["compiler"]>();
   const members=group.members.map((row,index)=>{
    const component=bytes(fixture.component+row.component),descriptor=bytes(fixture.descriptor+row.component),componentPath=join(root,index+".wasm"),descriptorPack=join(root,index+".semio");
    writeFileSync(componentPath,scenario.id==="component-edited"?bytes("edited"):component);writeFileSync(descriptorPack,descriptor);
    row.receipt={...row.receipt,wasmSha256:sha256(component),wasmBytes:component.length,semanticDescriptorSha256:sha256(descriptor)};
    row.compiler.originalArtifact={path:componentPath,sha256:scenario.id==="compiler-mismatch"?"0".repeat(64):row.receipt.wasmSha256,byteLength:component.length};
    references.set(row.component,row.compiler);
    return {shard:{component:row.component,package:row.package,apps:row.apps},model:{component:componentPath,descriptorPack,root:join(root,row.modelGeneration),intent:{cratePath:row.cratePath},receipt:row.receipt}};
   });
   const view={control:phase,source:{sourceDigest:group.sourceCutDigest},roster:{shards:members.map(row=>row.shard)},members,recheck:async()=>{}};
   const merged=bytes(fixture.merged),actor=bytes(fixture.actor),compiler=bytes(fixture.compiler);
   const creationTarget={appId:group.members[0]!.apps[0],artifactKind:"example.kind",artifactSchema:"example.schema"};
   const ports={basename,dirname,existsSync,mkdirSync,rmSync,isAbsolute,join,relative,sep,realpathSync,blake3Hex,observePhysicalFileV1,readPhysicalFileV1,trustedBootstrapBrowserActorV1,trustedBootstrapFsyncDirectory,trustedBootstrapWriteNew,trustedBootstrapFileObservationControlV1,createTrustedCatalogProvenanceDirectoryV1,trustedCatalogByteClaimV1,canonicalPhaseJsonV1,observeTrustedReleaseGroupTransportV1,trustedReleaseGroupOwnerDigestV1,trustedReleaseGroupDurableOwnerDigestV1,checkResourceLeaseControl:()=>10000,readTrustedFactorySourceV1:async()=>({codecOwner:group.codecOwner,creationTarget,packageId:group.packageId,descriptor:{claim:{byteLength:merged.length,sha256:sha256(merged)},bytes:merged}}),withRetainedHubProducedFactoryModelsV1:async(_:unknown,__:unknown,pluginId:string,body:Function)=>{expect(pluginId).toBe(group.pluginId);return body(view,references,{dataRoot:root});},withRetainedHubClosedBrowserActorV1:async(_:unknown,__:unknown,component:Uint8Array,body:Function)=>body({schema:group.members[0]!.actor.schema,codegenPolicy:group.members[0]!.actor.codegenPolicy,bytes:actor,byteLength:actor.length,sha256:sha256(actor),componentSha256:sha256(component),policySha256:group.members[0]!.actor.policySha256,importInterfaces:[],policyCanonical:"none",producer:{compiler:{bytes:compiler,byteLength:compiler.length,sha256:sha256(compiler)},runtime:{path:join(root,"runtime"),sha256:sha256(compiler),byteLength:compiler.length},inputs:[]}})};
   const run=new Function(...Object.keys(ports),code+";return withTrustedFactoryAssetsV1;")(...Object.values(ports));
   const action=run({},phase,group.pluginId,stageRoot,observationRoot,async({transport,ownerSha256,evidenceSha256,roster,actorProducers,creationTarget:observedTarget}:any)=>{
    expect(observedTarget).toEqual(creationTarget);
    expect(oracle(transport)).toBe(true);
    expect(ownerSha256).toBe(trustedReleaseGroupDurableOwnerDigestV1(transport));
    expect(evidenceSha256).toBe(trustedReleaseGroupOwnerDigestV1(transport));
    expect(ownerSha256).not.toBe(evidenceSha256);
    expect(roster.members.map((row:any)=>row.component)).toEqual(group.members.map(row=>row.component));
    expect(actorProducers.map((row:any)=>sha256(readFileSync(row.path)))).toEqual(roster.members.map((row:any)=>row.actorProducerSha256));
    if(scenario.id==="consumer-threw")throw Error("consumer");
   });
   if(scenario.accept)await expect(action).resolves.toBeUndefined();else await expect(action).rejects.toThrow();
   expect(existsSync(join(stageRoot,"packages",group.pluginId))).toBe(scenario.accept);
   expect(existsSync(join(observationRoot,"packages",group.pluginId))).toBe(scenario.accept);
  }finally{rmSync(root,{recursive:true,force:true});}
 }
});
