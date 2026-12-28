import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {isAbsolute,join} from "node:path";
import {buildSourceClosureNodeArgumentsV1} from "../🟨️.mjs";
import {SOURCE_CLOSURE_JSX_COMPILER_POLICY_V1,SOURCE_CLOSURE_TSX_COMPILER_V1,sourceClosureNodeReadCompilerImageV1,sourceClosureNodeCompilerMarkerV1} from "../🟨️jsx.mjs";
import * as fs from "node:fs";
import policy from "../../🧬️schema/🔣️.json";
import {runtimeExecutableForV1} from "../../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🏷️identity/🟦️.ts";

test("captured Node executes admitted TSX and rejects missing or changed authority",()=>{
 const artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!artifacts||!isAbsolute(artifacts))throw Error("Issued test artifacts required");
 const root=process.cwd(),area=mkdtempSync(join(artifacts,"node-jsx-")),image=sourceClosureNodeReadCompilerImageV1(root,fs,join,SOURCE_CLOSURE_JSX_COMPILER_POLICY_V1),marker=sourceClosureNodeCompilerMarkerV1(JSON.parse(image.manifest).version,image.bytes),react=JSON.parse(readFileSync(join(root,"node_modules","react","package.json"),"utf8")).version;
 const source='export async function runCapturedBuildSourceV1(){const x=<div>captured</div>;console.log(JSON.stringify({type:x.type,text:x.props.children}));}',bytes=Buffer.from(source),digest=createHash("sha256").update(bytes).digest("hex"),dir=join(area,"contents",digest.slice(0,2));mkdirSync(dir,{recursive:true});writeFileSync(join(dir,digest),bytes);
 const run=(imports:Record<string,string>)=>{const snapshot={version:1,root,entry:"semio-fixture.tsx",files:[{path:"semio-fixture.tsx",sha256:digest,size:bytes.length,imports}]},prepared=buildSourceClosureNodeArgumentsV1(snapshot,policy.definitions.Policy.const,256,"node");return Bun.spawnSync({cmd:[runtimeExecutableForV1("node"),...prepared.argv],stdin:Buffer.from(prepared.bootstrap),env:{...process.env,SEMIO_CONTENTS_DIRECTORY:area},stdout:"pipe",stderr:"pipe"});};
 try{
  const good=run({[SOURCE_CLOSURE_TSX_COMPILER_V1]:marker,"react/jsx-runtime":`installed:react@${react}`});expect(good.exitCode,good.stderr.toString()).toBe(0);expect(good.stdout.toString()).toContain('{"type":"div","text":"captured"}');
  expect(run({"react/jsx-runtime":`installed:react@${react}`}).exitCode).not.toBe(0);
  expect(run({[SOURCE_CLOSURE_TSX_COMPILER_V1]:marker.replace(/.$/,marker.endsWith("A")?"B":"A"),"react/jsx-runtime":`installed:react@${react}`}).exitCode).not.toBe(0);
  expect(run({[SOURCE_CLOSURE_TSX_COMPILER_V1]:marker}).exitCode).not.toBe(0);
  const wrong=run({[SOURCE_CLOSURE_TSX_COMPILER_V1]:marker,"react/jsx-runtime":"installed:react@0.0.0"}),absent=run({[SOURCE_CLOSURE_TSX_COMPILER_V1]:marker,"react/jsx-runtime":"installed:react@absent"});
  expect(wrong.exitCode).not.toBe(0);expect(wrong.stderr.toString()).toContain("Installed package identity differs");
  expect(absent.exitCode).not.toBe(0);expect(absent.stderr.toString()).toContain("declared absent but installed");
  expect(run({[SOURCE_CLOSURE_TSX_COMPILER_V1]:marker,"react/jsx-runtime":`installed:react@${react}`,"react/not-real?url":"installed:react@absent"}).exitCode).toBe(0);
  expect(run({[SOURCE_CLOSURE_TSX_COMPILER_V1]:marker,"react/jsx-runtime":`installed:react@${react}`,"react":"installed:react@0.0.0"}).exitCode).not.toBe(0);
 }finally{rmSync(area,{recursive:true,force:true});}
},30000);
