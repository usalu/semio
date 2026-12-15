/** 🎚️ Contract: the in-place reclaim and kick of an image issue every command through the Original control of the cycle and its narrower adapter signal together, so a derived signal never ends the command with "Owned capture requires its original signal" and the reclaim of a whole cycle never fails before its first command. @see ../../🧰️maintenance/🟦️.ts */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {declareLibraryBuildTestEnvelopeV1} from "../../../../../../../../🧪️testing/🪪️native-birth/🟦️.ts";
import {withBuildTestInvocationV1} from "../../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/📥️invocation/🟦️.ts";
import * as routing from "../../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {repositoryImageCommandRunnerV1} from "../../🧰️maintenance/🟦️.ts";
import corpus from "./🔣️.json" with {type:"json"};

declareLibraryBuildTestEnvelopeV1({suite:"storage-opening-processes",maximumElapsedMilliseconds:60000});

test("an image command honors the derived adapter signal under the Original control",()=>withBuildTestInvocationV1(async original=>{
 using oracle=new Database(":memory:");
 const expected=oracle.query("SELECT CASE WHEN $adapter='derived-fired' THEN 'cancelled' ELSE 'output' END AS outcome");
 const program=process.execPath,args=["-e","process.stdout.write('ok')"],output={maximumBytes:4096,maximumLines:64};
 for(const row of corpus.rows){
  const control=routing.createRequestedIssuedResourceControlV1(routing.createIssuedResourceControlV1(original,"test:image-command-"+row.adapter,12000),0,new AbortController().signal),run=repositoryImageCommandRunnerV1(control,process.cwd(),output);
  const adapter=row.adapter==="none"?undefined:new AbortController();if(row.adapter==="derived-fired")adapter!.abort(Error("adapter deadline"));
  const answer=await run(program,args,adapter?.signal).then(text=>text.trim()==="ok"?"output":"unexpected",()=>"cancelled");
  expect({outcome:answer},row.name).toEqual((expected.get({$adapter:row.adapter})) as never);
  expect(answer,row.name).toBe(row.outcome);
 }
}),60_000);

test("no image command of the maintenance or the refresh hands the derived adapter signal to the capture beside its control",()=>{
 for(const module of["../../🧰️maintenance/🟦️.ts","../../../🔄️refresh/🟦️.ts"]){
  const source=readFileSync(new URL(module,import.meta.url),"utf8");
  expect(source.match(/captureOwnedCommandV1\([^)]*\{[^}]*\.\.\.signal===undefined\?\{\}:\{signal\},control/gu)??[],module).toEqual([]);
 }
});
