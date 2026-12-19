/** 🧲️ Laws: a boot refused by the installed-drift guard is retried instead of remembered, and a transient resolution failure is never taken for an absent package. */
import{expect,test}from"bun:test";
import{sealedCanaryTransientV1}from"../../📤️promotion/🟦️.ts";
import{nxAuthorizerTransientResolutionV1}from"../../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts";
import{existsSync,mkdirSync,realpathSync,rmSync,writeFileSync}from"node:fs";
import{createRequire}from"node:module";
import{join}from"node:path";
import Ajv from"ajv";
import fixture from"./🔣️freshness.json";
import{resolveSealedImplementationV1}from"../../📤️promotion/🟦️.ts";
import{sealedEntryOfV1}from"../../🟦️.ts";
import{fixtureCaptureV1,fixtureEntryV1,makeFixtureWorkspaceV1,testPolicyV1}from"../🧫️fixtures/🟦️.ts";

const drift="error: Installed package changed since capture: @semio-tech/process/x.json (@semio-tech/process@absent -> installed). Fix: rerun";

test("the drift refusal of a boot is transient, an ordinary refusal and a success are not",()=>{
 expect(sealedCanaryTransientV1(1,null,drift)).toBe(true);
 expect(sealedCanaryTransientV1(1,null,"Installiertes Paket seit der Erfassung verändert: y (@semio-tech/process@absent -> installed)")).toBe(true);
 expect(sealedCanaryTransientV1(1,"SIGKILL","")).toBe(true);
 expect(sealedCanaryTransientV1(1,null,"SyntaxError: x")).toBe(false);
 expect(sealedCanaryTransientV1(0,null,drift)).toBe(false);
});

test("host pressure codes on an error or its causes are transient, a missing package is not",()=>{
 for(const code of["EMFILE","ENFILE","EAGAIN","EBUSY","EINTR","EIO","ENOMEM","ETIMEDOUT"]){
  expect(nxAuthorizerTransientResolutionV1(Object.assign(Error("x"),{code}))).toBe(true);
  expect(nxAuthorizerTransientResolutionV1(Error("wrapped",{cause:Object.assign(Error("y"),{code})}))).toBe(true);
 }
 expect(nxAuthorizerTransientResolutionV1(Object.assign(Error("x"),{code:"ENOENT"}))).toBe(false);
 expect(nxAuthorizerTransientResolutionV1(Error("Cannot find package"))).toBe(false);
 expect(nxAuthorizerTransientResolutionV1("EMFILE")).toBe(false);
});

test("an installed package invalidates an absent captured resolution even when source stamps are unchanged",async()=>{
 const validate=new Ajv().compile({type:"object",required:["specifier","package","version","expected"],properties:{specifier:{type:"string"},package:{type:"string"},version:{type:"string"},expected:{type:"array",items:{type:"string"},minItems:3,maxItems:3}},additionalProperties:false});
 expect(validate(fixture)).toBe(true);
 const root=makeFixtureWorkspaceV1(),directory=join(root,"node_modules",...fixture.package.split("/")),entry=sealedEntryOfV1(root,fixtureEntryV1,testPolicyV1);let captures=0;
 const capture=async(signal:AbortSignal)=>{captures++;const result=await fixtureCaptureV1(root)(signal),present=existsSync(directory),target="installed:"+fixture.package+"@"+(present?fixture.version:"absent");return{...result,structure:{directories:result.structure?.directories??[],observations:[...(result.structure?.observations??[]),{kind:"package" as const,specifier:fixture.specifier,from:".",candidate:present?"node_modules/"+fixture.package:null}]},snapshot:{...result.snapshot,files:result.snapshot.files.map(file=>file.path===fixtureEntryV1?{...file,imports:{...file.imports,[fixture.specifier]:target}}:file)}};};
 const options={capture,policy:testPolicyV1,loader:"fixture",load:async()=>({ok:true as const,milliseconds:0}),sleep:async()=>{}};
 try{
  expect<unknown>((await resolveSealedImplementationV1(root,entry,options)).status).toBe(fixture.expected[0]);
  expect<unknown>((await resolveSealedImplementationV1(root,entry,options)).status).toBe(fixture.expected[1]);
  mkdirSync(directory,{recursive:true});
  writeFileSync(join(directory,"package.json"),JSON.stringify({name:fixture.package,version:fixture.version,exports:{"./feature":"./feature.js"}}));writeFileSync(join(directory,"feature.js"),"export default 1;");
  expect(createRequire(join(root,fixtureEntryV1)).resolve(fixture.specifier)).toBe(realpathSync(join(directory,"feature.js")));
  expect<unknown>((await resolveSealedImplementationV1(root,entry,options)).status).toBe(fixture.expected[2]);
  expect(captures).toBe(2);
 }finally{rmSync(root,{recursive:true,force:true});}
},60_000);
