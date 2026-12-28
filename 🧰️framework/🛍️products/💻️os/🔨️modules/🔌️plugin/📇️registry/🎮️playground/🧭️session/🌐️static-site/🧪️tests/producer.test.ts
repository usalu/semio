import { test, expect } from "bun:test";
import { join, relative, resolve } from "node:path";
import { loadProductFunctionsV1 } from "@semio-tech/process/testing/extracted-function";

/** 🧪️ Runs the authored producer with explicit retained-model and destination ports. */
async function exercise(failRecheck = 0, snapshot = false) {
  const events:string[]=[], phase={signal:new AbortController().signal}, model={descriptor:"/workspace/crate/a/descriptor.json",control:phase,sources:{rows:[],sourceTreeDigest:"x"},intent:{cratePath:"crate/a",pluginId:"alpha"},pair:{semanticSha256:"same"},receipt:{packageId:"pkg"},recheck:async()=>{events.push("recheck");if(events.filter(event=>event==="recheck").length===failRecheck)throw Error("changed held model");}};
  const row={pluginId:"alpha",cratePath:"crate/a",dependsOn:[],consumes:[]}, pkg={manifestPath:"crate/a/Cargo.toml"}; let held=false;
  class BundleScript { repoRoot="/workspace"; invocation={capabilities:{}}; }
  const ports={
    BundleScript, join, relative, resolve, DESCRIPTOR_JSON_REL_PATH:["descriptor.json"],
    readArtifactBytesV1:async(path:string)=>{expect(held).toBe(true);expect(path).toBe(model.descriptor);return new TextEncoder().encode("{}");},
    readNativeCallerAuthorityV1:()=>({repositoryRoot:"/workspace",originalRoot:"/workspace",sourceRoot:snapshot?"/snapshot":"/workspace",original:{buildMode:"release"}}),
    registryCatalogInputView:()=>({readText:()=>"fixture"}), discoverCatalogPackages:()=>[pkg], generateComponentSourceRegistry:()=>[row],
    runtimeParseTomlV1:()=>({package:{metadata:{semio:{playground:[{variant:"demo"}]}}}}),
    parsePlaygroundsForCrate:()=>[{variant:"demo",pluginId:"alpha",app:"viewer"}], playgroundClosureRootsV1:()=>[{id:"alpha",appScoped:true}], runtimeComponentClosure:()=>["alpha"],
    scriptCompilerAdmissionControlV1:()=>phase,
    withComponentModelV1:async(_w:unknown,_i:unknown,_request:unknown,_c:unknown,body:(value:unknown)=>Promise<void>)=>{events.push("hold");held=true;try{await body(model);}finally{held=false;events.push("release");}},
    assertComponentCheckoutProvenanceV1:async()=>{expect(held).toBe(true);events.push("provenance");},
    parseCompiledComponentOwnerV1:()=>({pluginId:"alpha",packageId:"pkg"}),
    validateCatalogDescriptorPair:()=>({semanticSha256:"same",jsonPath:"descriptor",jsonBytes:new TextEncoder().encode("{}")}),
    pinnedChannelVersion:()=>"test",staleChannelDescribeOutputsV1:()=>[],
    generatePluginRegistry:()=>[{...row,contributes:[]}],projectPlaygroundRegistryV1:()=>[{variant:"demo"}],
    resolveLocalSiteClosureV1:(value:any)=>{expect(value.declared).toEqual(["alpha"]);expect(held).toBe(true);events.push("closure");},
    parseGeneratedCatalogProjectionV1:(value:unknown)=>value,
    stageLocalSiteSessionV1:async(_w:unknown,_i:unknown,_v:unknown,_p:unknown,_c:unknown,recheck:()=>Promise<void>)=>{expect(held).toBe(true);events.push("stage");await recheck();events.push("publish");await recheck();return {session:{plugins:[{}]}};},
    TAXONOMY:{},
  };
  const loaded=await loadProductFunctionsV1(new URL("../🏗️producer/🟦️.ts",import.meta.url),["LocalSiteSessionScript"],ports);
  const saved=process.env.S_HUB_URL;delete process.env.S_HUB_URL;
  try { await new loaded.LocalSiteSessionScript().run(["demo"]);return {events,failed:false}; }
  catch(error) { return {events,failed:true,error:String(error)}; }
  finally { if(saved===undefined)delete process.env.S_HUB_URL;else process.env.S_HUB_URL=saved; }
}

test("producer retains models across validation and transactional publication",async()=>{
 const result=await exercise();expect(result.failed).toBe(false);expect(result.events).toEqual(["hold","provenance","recheck","closure","stage","provenance","recheck","publish","provenance","recheck","release"]);
});
test("changed held model prevents publication and releases custody",async()=>{
 const result=await exercise(2);expect(result.failed).toBe(true);expect(result.error).toContain("changed held model");expect(result.events).not.toContain("publish");expect(result.events.at(-1)).toBe("release");
});
test("a foreign snapshot cannot claim a live-only producer",async()=>{
 const result=await exercise(0,true);expect(result.failed).toBe(true);expect(result.events).toEqual([]);
});
