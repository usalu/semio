import {test,expect} from "bun:test";
import {resolve} from "node:path";
import {loadProductFunctionsV1} from "@semio-tech/process/testing/extracted-function";

test("pinned local site proves held models and rechecks around publication",async()=>{
 const events:string[]=[],invocation={},control={signal:new AbortController().signal},lane={},model={intent:{mode:"release",pluginId:"alpha"},sources:{rows:[["src/a","a"]],sourceTreeDigest:"x"},receipt:{sourceTreeDigest:"x"}};
 let changed=false,live=true;
 const ports={requireIssuedScriptInvocationV1:()=>{},requireIssuedResourceControlInvocationV1:()=>{},requireIssuedResourceControlDescendantV1:()=>{},checkResourceLeaseControl:()=>{},readNativeCallerAuthorityV1:()=>({role:"build-orchestration",original:{buildMode:"release",arguments:["repo","dev","browser-site","demo","release"]}}),nativeBrowserSiteSelectionV1:(args:string[])=>args[2]==="browser-site"?{variant:args[3]}:undefined,requireFrozenReleaseSourceLaneV1:(_i:any,v:any)=>{if(v!==lane||!live)throw Error("lane closed");return {sourceRoot:"/cut",sourceDigest:"d"}},recheckHeldComponentModelV1:async(_i:any,v:any)=>{if(v!==model||changed)throw Error("model changed");events.push("model")},assertComponentCheckoutProvenanceV1:async(root:string)=>{expect(root).toBe("/cut");events.push("source")}};
 const api=await loadProductFunctionsV1(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/📸️local-site-proof/🧊️held.ts"),["requirePinnedLocalSiteSelectionV1","withFrozenLocalSiteHeldModelsV1"],ports);
 expect(()=>api.requirePinnedLocalSiteSelectionV1(invocation)).toThrow();
 expect(()=>api.requirePinnedLocalSiteSelectionV1(invocation,{lane,control})).not.toThrow();
 await api.withFrozenLocalSiteHeldModelsV1(invocation,control,lane,[model],async(recheck:any)=>{events.push("body");await recheck();});
 expect(events).toEqual(["model","source","source","model","body","model","source","source","model","model","source","source","model"]);
 await expect(api.withFrozenLocalSiteHeldModelsV1(invocation,control,lane,[{...model}],async()=>{})).rejects.toThrow("model changed");
 await expect(api.withFrozenLocalSiteHeldModelsV1(invocation,control,lane,[model,model],async()=>{})).rejects.toThrow();
 model.receipt.sourceTreeDigest="wrong";await expect(api.withFrozenLocalSiteHeldModelsV1(invocation,control,lane,[model],async()=>{})).rejects.toThrow("Exact held model sources required");model.receipt.sourceTreeDigest="x";
 changed=true;await expect(api.withFrozenLocalSiteHeldModelsV1(invocation,control,lane,[model],async()=>{})).rejects.toThrow("model changed");changed=false;live=false;
 await expect(api.withFrozenLocalSiteHeldModelsV1(invocation,control,lane,[model],async()=>{})).rejects.toThrow("lane closed");
});
