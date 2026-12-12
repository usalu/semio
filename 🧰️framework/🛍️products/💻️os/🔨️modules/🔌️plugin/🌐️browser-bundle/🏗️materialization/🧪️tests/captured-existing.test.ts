import {expect,test} from "bun:test";
import {dirname,join,relative} from "node:path";
import {createRequire} from "node:module";
import {readFile} from "node:fs/promises";
import {fileURLToPath} from "node:url";
import {captureCompilerBuildSourceClosureV1} from "../../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🏗️compiler/🟦️.ts";
import {buildSourceClosureStreamLoaderV1,buildSourceClosureIdentityV1} from "../../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🟦️.ts";
import {capturedLoaderPrefixV1} from "../../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🍞️bun/🚚️launch/🟨️.mjs";
import {runOwnedCommand} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️owned-execution/🟦️.ts";
import {withBuildTestInvocationV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/📥️invocation/🟦️.ts";
import {createIssuedResourceControlV1,scriptInvocationEnvironment} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

test("captured existing materializer loads without starting the fresh TypeScript rewriter",()=>withBuildTestInvocationV1(async original=>{
 const root=process.cwd(),entry=relative(root,fileURLToPath(new URL("./captured-existing.ts",import.meta.url))).replaceAll("\\","/"),control=createIssuedResourceControlV1(original,"test:captured-existing",60000);
 const snapshot=await captureCompilerBuildSourceClosureV1(root,entry,original,control,process.env,true),observed={stdout:"",stderr:""};
 const owner=snapshot.files.find(row=>row.path.endsWith("/🌐️browser-bundle/🏗️materialization/🟦️.ts")),target=owner?.imports["./🧬️jco-module-rewrites/🟦️.ts"];
 expect(target).toBeDefined();expect(snapshot.files.some(row=>row.path===target)).toBe(true);
 const viteOwner=snapshot.files.find(row=>row.path.endsWith("/⚡️caching/🌐️vite/🟦️.ts"));
 expect(viteOwner?.imports["vite/package.json"]).toMatch(/^installed:vite@/);
 await runOwnedCommand(process.execPath,[...capturedLoaderPrefixV1(buildSourceClosureStreamLoaderV1),buildSourceClosureIdentityV1(snapshot)],root,"captured-existing",30000,{auxiliaryInput:{version:1,text:JSON.stringify(snapshot)},control,signal:control.signal,env:scriptInvocationEnvironment(original,process.env),stdout:"ignore",output:{maximumBytes:8192,maximumLines:64},outputConsumer:(bytes,stream)=>{observed[stream]+=Buffer.from(bytes).toString("utf8");}});
 const row=JSON.parse(observed.stdout),require=createRequire(join(root,"package.json")),packageFile=require.resolve("vite/package.json");
 expect(row.kind,observed.stderr).toBe("captured-existing-ready");
 expect(row.vite).toEqual({packageFile,version:require("vite/package.json").version,cli:join(dirname(packageFile),"bin/vite.js")});
}),90000);

test("materializer startup keeps fresh rewrite module out of eager imports",async()=>{
 const source=await readFile(new URL("../🟦️.ts",import.meta.url),"utf8");
 expect(source).not.toMatch(/import\s*\{[^}]*rewriteJco[^}]*\}\s*from\s*["']/u);
});

test("deferred fresh rewriter still produces the browser factory",async()=>{
 const {jcoRewritersV1}=await import("../🟦️.ts"),source="export function instantiate(getCoreModule, imports, instantiateCore, options) {}";
 expect(jcoRewritersV1().rewriteJcoComponentFactory(source)).toContain("export const wasiImports = ");
});
