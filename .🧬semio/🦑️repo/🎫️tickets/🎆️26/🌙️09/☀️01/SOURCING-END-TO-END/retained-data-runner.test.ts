import {test,expect} from "bun:test";
import {relative} from "node:path";
import {fileURLToPath} from "node:url";
import {createScriptProcessEnvelope,withScriptProcessEnvelope,createIssuedResourceControlV1,scriptResourceProcessEnvironmentV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {runOwnedCommand} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {captureCompilerBuildSourceClosureV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🏗️compiler/🟦️.ts";
import {buildSourceClosureTextV1,buildSourceClosureStreamLoaderV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🟦️.ts";
import {capturedLoaderArgumentsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🍞️bun/🚚️launch/🟨️.mjs";

test("captured runner reads the actual held catalog publication data",async()=>{
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:retained-data",maximumElapsedMilliseconds:20000},{},Date.now()),async original=>{
  const root=process.cwd(),entry=relative(root,fileURLToPath(new URL("./retained-data-runner.ts",import.meta.url))),control=createIssuedResourceControlV1(original,"test:retained-data",0);
  const snapshot=await captureCompilerBuildSourceClosureV1(root,entry,original,control),publication=buildSourceClosureTextV1(snapshot);let output="";
  await runOwnedCommand(process.execPath,[...capturedLoaderArgumentsV1(buildSourceClosureStreamLoaderV1,[publication.sha256]),"/Users/ueli/.lv/o/3f08/c/2decfeb62fad"],root,"test:retained-data",10000,{control,signal:control.signal,env:scriptResourceProcessEnvironmentV1(control,process.env),output:{maximumBytes:4096,maximumLines:40},outputConsumer:(bytes,stream)=>{if(stream==="stdout")output+=Buffer.from(bytes).toString();},auxiliaryInput:{version:1,text:publication.text}});
  expect(output).toContain("retained-data-ok");
 });
});
