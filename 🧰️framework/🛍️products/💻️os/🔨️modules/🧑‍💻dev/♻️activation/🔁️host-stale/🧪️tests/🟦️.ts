import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {concurrentEditV1,churnProtocolV1} from "../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {hostStaleActivationV1,retryHostActivationV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import {createScriptProcessEnvelope,withScriptProcessEnvelope,withContainedScriptInvocationV1,withIssuedResourceControlV1,withRequestedIssuedResourceControlV1,requireIssuedScriptInvocationV1} from "@semio-tech/process/routing";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import ts from "typescript";

test("only the exact stale host is retried and refreshed before activation",async()=>{
 const db=new Database(":memory:");try{for(const row of fixture.cases){const error=hostStaleActivationV1({pluginId:row.host,kind:row.kind},"space","/fixture/space");const oracle=db.query("select ?='space' and ?='stale' eligible").get(row.host,row.kind) as {eligible:number};expect(Boolean(error)).toBe(Boolean(oracle.eligible));expect(Boolean(error)).toBe(row.eligible);}}finally{db.close();}
 const events:string[]=[];let calls=0;const value=await retryHostActivationV1("space",async()=>{events.push("activate");if(++calls===1)throw hostStaleActivationV1({pluginId:"space",kind:"stale"},"space","/fixture/space");return 7;},async()=>{events.push("refresh");},{sleep:async()=>{},onRetry:()=>{}});expect(value).toBe(7);expect(events).toEqual(["activate","refresh","activate"]);
 const other=concurrentEditV1("input","/fixture/other","other","build");await expect(retryHostActivationV1("space",async()=>{throw other;},async()=>{throw Error("unexpected refresh");},{sleep:async()=>{},onRetry:()=>{}})).rejects.toBe(other);
 const foreign=hostStaleActivationV1({pluginId:"other",kind:"stale"},"other","/fixture/other");await expect(retryHostActivationV1("space",async()=>{throw foreign;},async()=>{throw Error("unexpected refresh");},{sleep:async()=>{},onRetry:()=>{}})).rejects.toBe(foreign);
 const stopped=new AbortController(),reason=Error("cancelled");stopped.abort(reason);await expect(retryHostActivationV1("space",async()=>7,async()=>{}, {signal:stopped.signal})).rejects.toBe(reason);
 let refreshCalls=0;const failure=hostStaleActivationV1({pluginId:"space",kind:"stale"},"space","/fixture/space");await expect(retryHostActivationV1("space",async()=>{throw failure;},async()=>{refreshCalls++;throw failure;},{sleep:async()=>{},onRetry:()=>{}})).rejects.toBe(failure);expect(refreshCalls).toBe(1);
 let attempts=0,refreshes=0;await expect(retryHostActivationV1("space",async()=>{attempts++;throw hostStaleActivationV1({pluginId:"space",kind:"stale"},"space","/fixture/space");},async()=>{refreshes++;},{sleep:async()=>{},onRetry:()=>{}})).rejects.toThrow();expect(attempts).toBe(churnProtocolV1().profiles.build.maximumAttempts);expect(refreshes).toBe(attempts-1);
});

test("serve-existing reports stale publication once and preserves real file churn",async()=>{
 const api=await import("../🟦️.ts"),{isConcurrentEditV1}=await import("../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts");
 const db=new Database(":memory:");
 try{
  for(const row of fixture.serveExisting){
   const source=row.cause==="stale-host"?api.hostStaleActivationV1({pluginId:"cad",kind:"stale",detail:"first changed: engine.rs"},"cad","/fixture/cad"):row.cause==="changed-file"?concurrentEditV1("bytes","/fixture/catalog","changed","build"):Error("ordinary");
   const error=api.serveExistingHostActivationErrorV1(source);
   const oracle=db.query("select ?='changed-file' as retry").get(row.cause) as {retry:number};
   expect(isConcurrentEditV1(error)).toBe(Boolean(oracle.retry));
   expect(isConcurrentEditV1(error)).toBe(row.retry);
   if(row.cause==="stale-host")expect(error).toHaveProperty("message","Host component cad is stale — first changed: engine.rs");
   else expect(error).toBe(source);
  }
 }finally{db.close();}
});

test("actual root and activation wire the stale host guard before publication",()=>{
 const activation=readFileSync(resolve(import.meta.dir,"../../🏃️execution/🟦️.ts"),"utf8"),root=readFileSync(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🟦️.ts"),"utf8");
 expect(activation).toContain('host?.kind === "stale"');expect(activation.indexOf("throw hostStaleActivationV1")).toBeLessThan(activation.indexOf("await collectActivationArtifactsV1"));expect(root).toContain("withContainedScriptInvocationV1(invocation");expect(root).toContain("new Set([hostId])");expect(root).toContain("retryHostActivationV1(hostId");expect(root).toContain("throw serveExistingHostActivationErrorV1(outcome.error)");
 for(const [name,text] of [["activation",activation],["root",root]])expect((ts.createSourceFile(name!,text!,ts.ScriptTarget.Latest,true) as ts.SourceFile&{parseDiagnostics:readonly ts.Diagnostic[]}).parseDiagnostics).toHaveLength(0);
});

test("contained tracked stale attempt leaves its issued original open for warm refresh",async()=>{
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"stale-host-fixture",maximumElapsedMilliseconds:5000},{fixture:"stale"},Date.now()),async original=>{
  let attempts=0,refreshed=0;const actual=await retryHostActivationV1("space",async()=>{const result=await withContainedScriptInvocationV1(original,inner=>withIssuedResourceControlV1(inner,"activation:fixture",0,control=>withRequestedIssuedResourceControlV1(control,0,async()=>{if(++attempts===1)throw hostStaleActivationV1({pluginId:"space",kind:"stale"},"space","/fixture/space");return "active";})));if(result.status==="failed")throw result.error;return result.value;},async()=>{requireIssuedScriptInvocationV1(original);refreshed++;},{sleep:async()=>{},onRetry:()=>{}});expect(actual).toBe("active");expect(attempts).toBe(2);expect(refreshed).toBe(1);requireIssuedScriptInvocationV1(original);
 });
});
