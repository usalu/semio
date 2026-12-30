import {test,expect} from "bun:test";
import {resolve,join} from "node:path";
import {loadProductFunctionsV1} from "@semio-tech/process/testing/extracted-function";
test("held Vite publication preserves recheck and no-preview behavior",async()=>{
 const events:string[]=[],signal=new AbortController().signal;
 const ports={readStaticSiteMetadataV1:async()=>({}),withPreviewFiles:async()=>{throw Error("unexpected preview")},readFile:async()=>new Uint8Array(),resolve,join,STATIC_SITE_IMAGE:"image",sayDevV1:()=>{},publishStaticSiteV1:async(path:string,target:string,options:any)=>{events.push("publish");expect(path).toBe("/held-vite");expect(target).toBe("/workspace/out");expect(options.bootPlugin).toBe("trinity");return {}},reportStaticSiteV1:()=>events.push("report")};
 const source=new URL("./🗑️generated/mf/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️site/🟦️.ts",import.meta.url),{publishLocalSiteArtifactV1}=await loadProductFunctionsV1(source,["publishLocalSiteArtifactV1"],ports),artifact={path:"/held-vite",control:{signal},recheck:async()=>{events.push("recheck")}};
 await publishLocalSiteArtifactV1("/workspace",{},"trinity-jack","out","trinity",artifact);expect(events).toEqual(["recheck","publish","recheck","report"]);events.length=0;artifact.recheck=async()=>{throw Error("source changed")};await expect(publishLocalSiteArtifactV1("/workspace",{},"trinity-jack","out","trinity",artifact)).rejects.toThrow("source changed");expect(events).toEqual([]);
});
