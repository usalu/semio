import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {isDeepStrictEqual} from "node:util";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,relative,sep} from "node:path";
import ts from "typescript";
import {readPhysicalFileV1} from "@semio-tech/framework-filesystem/observation";
import {trustedCatalogByteClaimV1} from "../../../../🟦️.ts";
import {readReleaseFactoryShardRosterV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🔎️discovery/🧩️factory-shards/🟦️.ts";
import fixture from "./source.json" with {type:"json"};
const sha=(text:string)=>createHash("sha256").update(text).digest("hex");

test("factory source bytes and explicit codec choice must belong to the same captured generation",async()=>{
 const source=readFileSync(new URL("../🧬️source/🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("source.ts",source,ts.ScriptTarget.Latest,true);
 const declaration=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="readTrustedFactorySourceV1");
 const code=ts.transpileModule(declaration!.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext}}).outputText.replaceAll("export ","");
 for(const scenario of fixture.cases){
  const root=mkdtempSync(join(process.env.SEMIO_TEST_SCRATCH??tmpdir(),"a-"));
  try{
   const path="p/Cargo.toml",descriptor="p/descriptor.semio",target={pluginId:"example",packageName:"aggregate",packageId:"semio:example",ownerRoot:join(root,"p")};
   mkdirSync(target.ownerRoot);
   let manifest=scenario.id==="missing-codec-owner"?fixture.manifest.replace('factory-codec-owner="editor"\n',""):fixture.manifest;
   if(scenario.id==="no-creation-target")manifest=manifest.replace('factory-creation-target={app="example#editor",artifact="example.kind",schema="example.schema"}\n',"");
   if(scenario.id==="foreign-creation-app")manifest=manifest.replace('app="example#editor"','app="foreign#editor"');
   writeFileSync(join(root,path),manifest);writeFileSync(join(root,descriptor),scenario.id==="edited-descriptor"?"edited":fixture.descriptor);
   const ledger=new Map([[path,scenario.id==="foreign-authority"?sha("foreign"):sha(manifest)],[descriptor,sha(fixture.descriptor)]]);
   const view={source:{sourceRoot:root},roster:{plugin:target.pluginId,owner:{manifest:path,name:target.packageName},shards:[{package:"editor",manifest:"f/Cargo.toml",component:"editor",apps:["example#editor"]}]}};
   const defaults={maxBytes:65536,maxWork:500,chunkBytes:32,cancelled:()=>false,remainingMs:()=>1e4,onProgress:()=>{}};
   const ports={isDeepStrictEqual,join,relative,sep,readPhysicalFileV1,readReleaseFactoryShardRosterV1,trustedCatalogByteClaimV1,DESCRIPTOR_PACK_FILENAME:"descriptor.semio",componentStageTargetV1:()=>target,readCheckoutSnapshotRowsV1:async()=>ledger};
   const run=new Function(...Object.keys(ports),code+";return readTrustedFactorySourceV1;")(...Object.values(ports));
   const action=run(view,defaults);
   if(scenario.accept){
    const value=await action;
    expect(value.codecOwner).toBe("editor");expect(value.packageId).toBe(target.packageId);
    expect(value.creationTarget).toEqual(scenario.id==="no-creation-target"?undefined:{appId:"example#editor",artifactKind:"example.kind",artifactSchema:"example.schema"});
    expect(value.descriptor.claim.sha256).toBe(sha(fixture.descriptor));
   }else await expect(action).rejects.toThrow();
  }finally{rmSync(root,{recursive:true,force:true});}
 }
});
