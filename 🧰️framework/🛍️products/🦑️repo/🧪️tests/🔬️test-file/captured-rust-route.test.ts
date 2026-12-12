import {expect,test} from "bun:test";
import {relative} from "node:path";
import {fileURLToPath} from "node:url";
import {captureCompilerBuildSourceClosureV1} from "../../🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🏗️compiler/🟦️.ts";
import {buildSourceClosureStreamLoaderV1,buildSourceClosureIdentityV1} from "../../🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🟦️.ts";
import {capturedLoaderPrefixV1} from "../../🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🍞️bun/🚚️launch/🟨️.mjs";
import {runOwnedCommand} from "../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️owned-execution/🟦️.ts";
import {withBuildTestInvocationV1} from "../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/📥️invocation/🟦️.ts";
import {createIssuedResourceControlV1,scriptInvocationEnvironment} from "../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

test("captured registered Rust dry route selects the actual Cargo target",()=>withBuildTestInvocationV1(async original=>{
 const root=process.cwd(),entry=relative(root,fileURLToPath(new URL("./captured-rust-route.ts",import.meta.url))).replaceAll("\\","/"),control=createIssuedResourceControlV1(original,"test:captured-rust-route",60000);
 const snapshot=await captureCompilerBuildSourceClosureV1(root,entry,original,control,process.env,true),observed={stdout:"",stderr:""};
 const owner=snapshot.files.find(row=>row.path.endsWith("/🔬️test-file/🟦️.ts")),target=owner?.imports["../../🗂️workspaces/🦀️cargo/🟦️.ts"];
 expect(target).toBeDefined();expect(snapshot.files.some(row=>row.path===target)).toBe(true);
 await runOwnedCommand(process.execPath,[...capturedLoaderPrefixV1(buildSourceClosureStreamLoaderV1),buildSourceClosureIdentityV1(snapshot)],root,"captured-rust-route",30000,{auxiliaryInput:{version:1,text:JSON.stringify(snapshot)},control,signal:control.signal,env:scriptInvocationEnvironment(original,process.env),stdout:"ignore",output:{maximumBytes:8192,maximumLines:64},outputConsumer:(bytes,stream)=>{observed[stream]+=Buffer.from(bytes).toString("utf8");}});
 expect(observed.stdout,observed.stderr).toContain("captured-registered-rust-route-ready");
}),90000);
