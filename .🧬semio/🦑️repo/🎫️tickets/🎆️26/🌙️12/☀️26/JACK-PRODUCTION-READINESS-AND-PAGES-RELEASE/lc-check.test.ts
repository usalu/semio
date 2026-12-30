import {test,expect} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve,join} from "node:path";
import {loadProductFunctionsV1} from "@semio-tech/process/testing/extracted-function";
const ticket=import.meta.dir;
const site="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️site/🟦️.ts";
const dist="🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📜️script.ts";
test("accepted distribution compiles with first-line shebang and guarded projection",async()=>{
 const source=await readFile(join(ticket,"🗑️generated/lc/tree",dist),"utf8");
 expect(source.startsWith("#!/usr/bin/env repo\n")).toBe(true);
 expect(()=>new Bun.Transpiler({loader:"ts"}).transformSync(source)).not.toThrow();
 expect(source).toMatch(/consumeRequiredSiteOutputV1\(\s*accept\s*=>\s*this\.runBuild\(\s*args\s*,\s*accept\s*,\s*expectedProjection\s*\)/u);
 const guard=source.indexOf("requireLocalSiteProjectionV1(expectedProjection,variant,projection)");
 expect(guard).toBeGreaterThan(-1);expect(source.indexOf("selectProductionBrowserComponents(session,variant",guard)).toBeGreaterThan(guard);
});
test("accepted output reaches the publication owner",async()=>{
 const events:string[]=[],signal=new AbortController().signal;
 const ports={readStaticSiteMetadataV1:async()=>({}),previewFiles:async()=>new Map(),readFile:async()=>new Uint8Array(),resolve,join,STATIC_SITE_IMAGE:"image",sayDevV1:()=>{},publishStaticSiteV1:async(path:string,target:string,options:any)=>{events.push("publish");expect(path).toBe("/held-vite");expect(target).toBe("/workspace/out");expect(options.bootPlugin).toBe("trinity");return {};},reportStaticSiteV1:()=>events.push("report")};
 const {publishLocalSiteArtifactV1}=await loadProductFunctionsV1(new URL("./🗑️generated/lb/tree/"+site,import.meta.url),["publishLocalSiteArtifactV1"],ports);
 await publishLocalSiteArtifactV1("/workspace",{},"trinity-jack","out","trinity",{path:"/held-vite",control:{signal},recheck:async()=>{events.push("recheck");}});
 expect(events).toEqual(["recheck","publish","recheck","report"]);
});
