import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {isDeepStrictEqual} from "node:util";
import {dirname,join} from "node:path";
import ts from "typescript";
import {blake3Hex} from "@semio-tech/framework-hash";
import {decodePackValue,encodePackValue,packValueToExactJson} from "@semio-tech/framework-os";
import {trustedBootstrapDescriptorClaims,trustedBootstrapResolveDependencies} from "../../../../../🧮️bootstrap-claims/🟦️.ts";
import {trustedBootstrapReadRegular} from "../../../../../🧭️bootstrap-selection/🟦️.ts";
import {trustedBootstrapFsyncDirectory,trustedBootstrapWriteNew} from "../../../../../🗃️bootstrap-bundle/🟦️.ts";
import {createTrustedCatalogProvenanceDirectoryV1} from "../../../../../🟦️.ts";
import {buildTrustedBundleGroupedPackageV1} from "../../../../../../../🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️group-package/🟦️.ts";
import packageFixture from "../../../../../../../🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️group-package/🧪️tests/🔣️.json" with {type:"json"};
import {canonicalPhaseJsonV1} from "../../../../../♻️phase-receipts/🟦️.ts";
import {trustedReleaseGroupOwnerDigestV1} from "../../../../../../../🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️group-transport/🔏️owner/🟦️.ts";
import {trustedReleaseGroupDurableOwnerDigestV1} from "../../../../../../../🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️group-transport/🔏️owner/🏠️durable/🟦️.ts";
import rosterFixture from "../../../../../../../🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️factory-roster/🧪️tests/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

const sha256=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");

test("grouped package staging derives the open targets and uses only the explicit factory codec owner",async()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("package.ts",source,ts.ScriptTarget.Latest,true);
 const names=["factoryCatalogFactsV1","withMaterializedTrustedFactoryGroupPackageV1"];
 const declarations=tree.statements.filter(node=>ts.isFunctionDeclaration(node)&&node.name&&names.includes(node.name.text));
 const code=ts.transpileModule(declarations.map(node=>node.getText(tree)).join("\n"),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext}}).outputText.replaceAll("export ","");
 for(const scenario of fixture.cases){
  const root=mkdtempSync(join(process.env.SEMIO_TEST_SCRATCH??tmpdir(),"a-"));
  try{
   const group=structuredClone(packageFixture.package.group),identity={pluginId:group.pluginId,packageId:group.packageId,version:"1.0.0"},stage={assets:join(root,"a"),observations:join(root,"o"),work:join(root,"w")};
   for(const path of Object.values(stage))mkdirSync(path);
   const desc=encodePackValue({role:"plugin",packageId:identity.packageId,executionProtocol:{appChannelVersion:27},manifest:{pluginId:identity.pluginId,version:identity.version,dependencies:[]}});
   const descriptorPath=join(stage.assets,group.descriptor.path);mkdirSync(dirname(descriptorPath),{recursive:true});writeFileSync(descriptorPath,desc);
   group.descriptor={...group.descriptor,byteLength:desc.byteLength,sha256:sha256(desc)};
   if(scenario.id==="stale")group.descriptor.sha256="0".repeat(64);
   const owner=group.factories.find(member=>member.component===group.codecOwner)!,approved=group.factories[0]!.apps[0]!;
   const codec={artifactKind:"docs.test",artifactSchema:"docs.test.v1",packSchemaHash:"a".repeat(64)},tool={path:join(root,"emitter"),control:{},recheck:async()=>{}};
   const issuer={context:{invocation:{}},view:{control:{},source:{sourceRoot:root}},production:{emitter:tool}},events:string[]=[];
   const manifestData={pluginId:group.pluginId,packageId:group.packageId,version:identity.version,sourceCutDigest:group.sourceCutDigest,descriptorSha256:group.descriptor.sha256,defaultComponent:group.factories[0]!.component,factories:group.factories.map(row=>({component:row.component,package:row.package,apps:row.apps,componentSha256:row.componentFile.sha256})),files:[]};
   const manifest=new TextEncoder().encode(canonicalPhaseJsonV1(manifestData)+"\n"),module={manifest,sha256:sha256(manifest),blake3:blake3Hex(manifest),byteLength:manifest.length};
   const creationTarget=scenario.id==="hosted"?{appId:approved,artifactKind:codec.artifactKind,artifactSchema:codec.artifactSchema}:undefined;
   const assets={transport:group,creationTarget,roster:rosterFixture.group,ownerSha256:trustedReleaseGroupDurableOwnerDigestV1(group),evidenceSha256:trustedReleaseGroupOwnerDigestV1(group)};
   const ports={createHash,isDeepStrictEqual,canonicalPhaseJsonV1,join,decodePackValue,packValueToExactJson,checkResourceLeaseControl:()=>1e4,DOCUMENT_EXECUTION_TARGET_DESCRIPTOR_MAX_BYTES:4194304,buildTrustedBundleGroupedPackageV1,trustedBootstrapDescriptorClaims,trustedBootstrapResolveDependencies,trustedBootstrapReadRegular,trustedBootstrapFsyncDirectory,trustedBootstrapWriteNew,createTrustedCatalogProvenanceDirectoryV1,trustedBootstrapDescriptorKindsV1:()=>scenario.id==="native"?[{id:codec.artifactKind,schema:codec.artifactSchema}]:[],trustedBootstrapHostedKindsV1:()=>({rows:scenario.id==="native"?[]:[codec],unowned:new Set(),unbound:new Set()}),trustedBootstrapComponentCodecRowsV1:async(_:unknown,__:unknown,source:unknown,emitter:unknown,path:unknown)=>{expect(source).toBe(root);expect(emitter).toBe(tool.path);expect(path).toBe(join(stage.assets,owner.componentFile.path));events.push("codec");return{rows:[codec],unowned:new Set()};},trustedBootstrapHubOpenTargetsV1:async(_:unknown,__:unknown,pluginId:string,descriptor:Uint8Array,rows:unknown)=>{expect(rows).toEqual([codec]);expect(sha256(descriptor)).toBe(group.descriptor.sha256);events.push("targets");return[{...codec,pluginId,appId:approved,surfaceId:approved,windowKindId:"window",role:"editor",rendererTarget:"wasm",parentDialect:{artifactKind:codec.artifactKind,standard:"test",subset:"base"},grant:{read:true,write:true,observe:true}}];},withTrustedFactoryAssetsV1:async(_:unknown,__:unknown,id:string,assetRoot:string,_obs:string,callback:Function,options:unknown)=>{expect([id,assetRoot,options]).toEqual([identity.pluginId,stage.assets,{facet:"browser"}]);return callback(assets,issuer);},withRetainedGroupedModuleStagingV1:async(_:unknown,phase:unknown,view:unknown,blobRoot:string,callback:Function)=>{expect(phase).toBe(issuer.view.control);expect(view).toBe(issuer.view);expect(blobRoot).toBe(join(stage.assets,"plugin-modules"));return callback(module);}};
   const run=new Function(...Object.keys(ports),code+";return withMaterializedTrustedFactoryGroupPackageV1;")(...Object.values(ports));
   const emitted=run({},issuer.view.control,{...identity,closure:[identity],dependencyCodecs:{}},stage,async(row:any)=>{
    expect(row.version).toBe(identity.version);expect(row.openTargets[0].appId).toBe(approved);
    expect(sha256(readFileSync(join(stage.assets,row.pluginModule.path)))).toBe(module.sha256);
    const witnessBytes=readFileSync(join(stage.assets,row.releaseWitness.path));
    expect(sha256(witnessBytes)).toBe(row.releaseWitness.sha256);
    const witness=JSON.parse(witnessBytes.toString("utf8"));
    expect(witness.transport).toEqual(group);expect(witness.moduleRecord).toEqual(row.pluginModule);
    expect(row.creationTarget).toEqual(creationTarget);expect(witness.creationTarget).toEqual(creationTarget);
    expect(witness.roster.members.every((member:any)=>!("path" in member.compiler.originalArtifact))).toBe(true);
    return row.nativeCodecs;
   });
   if(scenario.accept)await expect(emitted).resolves.toEqual(scenario.id==="native"?[codec]:[]);else await expect(emitted).rejects.toThrow("descriptor changed");
   expect(events).toEqual(scenario.id==="stale"?[]:scenario.id==="native"?["codec","targets"]:["targets"]);
   expect(existsSync(join(stage.assets,"packages",identity.pluginId,"plugin-module.json"))).toBe(scenario.accept);
  }finally{rmSync(root,{recursive:true,force:true});}
 }
});
