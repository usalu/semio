import {withFrozenLocalSiteHeldModelsV1,requirePinnedLocalSiteSelectionV1} from "../🧊️held.ts";
import {test,expect} from "bun:test";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync,unlinkSync,chmodSync,statSync} from "node:fs";
import {join,dirname,relative,isAbsolute,sep} from "node:path";
import {realpath} from "node:fs/promises";
import {loadProductFunctionsV1} from "@semio-tech/process/testing/extracted-function";
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {captureCheckoutSnapshotV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {cargoProvenanceRowsDigestV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts";
import {createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope} from "@semio-tech/process/routing";
import {createNativeBuildCallerCapabilitiesV1} from "../../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🟦️.ts";
import {withFrozenReleaseSourceLaneV1,requireFrozenReleaseSourceLaneV1} from "../../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/🧊️release-lane/🟦️.ts";
import {readComponentModelIntentV1} from "../../📋️contract/🟦️.ts";
import {assertComponentCheckoutProvenanceV1} from "../../📸️provenance/🟦️.ts";
import {readArtifactBytesV1} from "../../../🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import {DESCRIPTOR_JSON_REL_PATH} from "../../../📇️registry/🔎️discovery/🟦️.ts";
import {CATALOG_DESCRIPTOR_MAX_BYTES,CATALOG_DESCRIPTOR_PACK_FILENAME} from "../../../📇️registry/✅️catalog-verification/🟦️.ts";
import {requireExactLocalSiteDescriptorV1} from "../📄️descriptor.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

test("the actual issued managed cut stays held through physical source and byte-pair checks",async()=>{
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("Ticket artifacts required");
 const box=realpathSync(mkdtempSync(join(output,"hs-"))),workspace=join(box,"w"),old=process.env.SEMIO_LAND_CACHE;process.env.SEMIO_LAND_CACHE=join(box,"c");
 const crate="artifact/pkg/rust",source=crate+"/source.rs",authored=join(workspace,crate,...DESCRIPTOR_JSON_REL_PATH),pack=join(dirname(authored),CATALOG_DESCRIPTOR_PACK_FILENAME),modelJson=join(box,"model.json"),modelPack=join(box,"model.pack");
 mkdirSync(join(workspace,crate),{recursive:true});writeFileSync(join(workspace,source),"fn unit() {}\n");writeFileSync(authored,"{}\n");writeFileSync(pack,"pack");writeFileSync(modelJson,"{}\n");writeFileSync(modelPack,"pack");
 const sha=createHash("sha256").update("fn unit() {}\n").digest("hex"),rows=[[source,sha],[crate+"/absent.rs",null]] as const,events:string[]=[];
 try{
  const cut=await captureCheckoutSnapshotV1({workspace,entries:["artifact"]}),caps=createNativeBuildCallerCapabilitiesV1(workspace,["dev","browser-site","demo","release","--component-source="+cut.digest],"semio",{SEMIO_BUILD_MODE:"release"});
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:site-proof",maximumElapsedMilliseconds:20000},caps,Date.now()),async invocation=>{
   const control=createIssuedResourceControlV1(invocation,"site-proof",0),intent={version:1,mode:"release",pluginId:"demo",cratePath:crate};
   const model={intent,control,descriptor:modelJson,descriptorPack:modelPack,sources:{rows,sourceTreeDigest:cargoProvenanceRowsDigestV1(rows)},recheck:async()=>events.push("model-recheck")};
   const ports={schema,validateJsonSchemaSubset,readComponentModelIntentV1,requireFrozenReleaseSourceLaneV1,assertComponentCheckoutProvenanceV1,readArtifactBytesV1,requireExactLocalSiteDescriptorV1,realpath,relative,isAbsolute,sep,join,dirname,DESCRIPTOR_JSON_REL_PATH,CATALOG_DESCRIPTOR_PACK_FILENAME,CATALOG_DESCRIPTOR_MAX_BYTES,
    withComponentModelV1:async(_w:unknown,_i:unknown,_v:unknown,_c:unknown,body:any)=>{events.push("model-hold");try{return await body(model)}finally{events.push("model-release")}}};
   const {withFrozenLocalSiteModelsV1}=await loadProductFunctionsV1(new URL("../🧊️held.ts",import.meta.url),["withFrozenLocalSiteModelsV1"],ports);
   let expired:unknown;
   await withFrozenReleaseSourceLaneV1(workspace,cut,invocation,control,async lane=>{
    expired=lane;
    expect(()=>requirePinnedLocalSiteSelectionV1(invocation)).toThrow();requirePinnedLocalSiteSelectionV1(invocation,{lane,control});
    await withFrozenLocalSiteHeldModelsV1(invocation,control,lane,[model] as never,async recheck=>{await recheck()});
    writeFileSync(authored,"{\"fileTypes\":[\"psd\"]}\n");
    writeFileSync(modelJson,"{\"fileTypes\":[\"psd\"]}\n");
    await withFrozenLocalSiteHeldModelsV1(invocation,control,lane,[model] as never,async recheck=>{await recheck()});
    await expect(withFrozenLocalSiteHeldModelsV1(invocation,control,lane,[model] as never,async()=>{writeFileSync(pack,"stale")})).rejects.toThrow("Exact authored local-site descriptor required: pack");
    writeFileSync(pack,"pack");
    const jsonPath=relative(workspace,authored).split(sep).join("/");
    const inputRows=[...rows,[jsonPath,createHash("sha256").update("{}\n").digest("hex")] as const].sort(([left],[right])=>left<right?-1:left>right?1:0);
    const inputModel={...model,sources:{rows:inputRows,sourceTreeDigest:cargoProvenanceRowsDigestV1(inputRows)}};
    await expect(withFrozenLocalSiteHeldModelsV1(invocation,control,lane,[inputModel] as never,async()=>{})).rejects.toThrow("A published local-site descriptor is a compiler input");
    writeFileSync(authored,"{}\n");writeFileSync(modelJson,"{}\n");
    const sibling=createIssuedResourceControlV1(invocation,"other",0);await expect(withFrozenLocalSiteHeldModelsV1(invocation,sibling,lane,[model] as never,async()=>{})).rejects.toThrow();
    const sourceMode=statSync(join(cut.root,source)).mode&0o777,dirMode=statSync(join(cut.root,crate)).mode&0o777;chmodSync(join(cut.root,source),0o600);await expect(withFrozenLocalSiteHeldModelsV1(invocation,control,lane,[model] as never,async()=>{writeFileSync(join(cut.root,source),"tampered")})).rejects.toThrow();writeFileSync(join(cut.root,source),"fn unit() {}\n");chmodSync(join(cut.root,source),sourceMode);
    chmodSync(join(cut.root,crate),0o700);await expect(withFrozenLocalSiteHeldModelsV1(invocation,control,lane,[model] as never,async()=>{writeFileSync(join(cut.root,crate,"absent.rs"),"appeared")})).rejects.toThrow();unlinkSync(join(cut.root,crate,"absent.rs"));chmodSync(join(cut.root,crate),dirMode);
    await expect(withFrozenLocalSiteHeldModelsV1(invocation,control,lane,[model] as never,async()=>{writeFileSync(modelPack,"different")})).rejects.toThrow();writeFileSync(modelPack,"pack");
    await withFrozenLocalSiteModelsV1(workspace,invocation,control,lane,{version:1,models:[intent]},async(_models:unknown,recheck:()=>Promise<void>)=>{expect(events).not.toContain("model-release");await recheck();});
    await expect(withFrozenLocalSiteModelsV1(workspace,invocation,control,lane,{version:1,models:[intent]},async()=>{writeFileSync(modelJson,"{ }\n")})).rejects.toThrow("Exact authored local-site descriptor required");
   });
   await expect(withFrozenLocalSiteModelsV1(workspace,invocation,control,expired,{version:1,models:[intent]},async()=>{})).rejects.toThrow("Live frozen release source custody required");
  });
  for(const args of [["dev","browser-site","demo","release"],["dev","browser-site","demo","release","--component-source="+"b".repeat(64)]]){
   const wrong=createNativeBuildCallerCapabilitiesV1(workspace,args,"semio",{SEMIO_BUILD_MODE:"release"});
   await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:site-proof-wrong",maximumElapsedMilliseconds:20000},wrong,Date.now()),async invocation=>{const control=createIssuedResourceControlV1(invocation,"site-proof-wrong",0);await withFrozenReleaseSourceLaneV1(workspace,cut,invocation,control,async lane=>{expect(()=>requirePinnedLocalSiteSelectionV1(invocation,{lane,control})).toThrow("Exact selected native component source required");await expect(withFrozenLocalSiteHeldModelsV1(invocation,control,lane,[],async()=>{})).rejects.toThrow("Exact selected native component source required")})});
  }
 }finally{if(old===undefined)delete process.env.SEMIO_LAND_CACHE;else process.env.SEMIO_LAND_CACHE=old;rmSync(box,{recursive:true,force:true})}
},30000);
