/** 🎚️ Contract: the in-place reclaim and kick of an image issue every command through the Original control of the cycle and its narrower adapter signal together, so a derived signal never ends the command with "Owned capture requires its original signal" and the reclaim of a whole cycle never fails before its first command. @see ../../🧰️maintenance/🟦️.ts */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync,mkdtempSync,writeFileSync,rmSync,openSync,closeSync} from "node:fs";
import {join} from "node:path";
import {spawnSync} from "node:child_process";
import Ajv from "ajv";
import {declareLibraryBuildTestEnvelopeV1} from "../../../../../../../../🧪️testing/🪪️native-birth/🟦️.ts";
import {withBuildTestInvocationV1} from "../../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/📥️invocation/🟦️.ts";
import * as routing from "../../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {repositoryImageCommandRunnerV1} from "../../🧰️maintenance/🟦️.ts";
import corpus from "./🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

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

test.skipIf(process.platform!=="darwin")("a backing census handles an absent or unheld image without closing the Original",()=>withBuildTestInvocationV1(async original=>{
 const directory=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"census-")),image=join(directory,"fixed.dmg"),output={maximumBytes:4096,maximumLines:64};
 try{
  expect(new Ajv({strict:false}).validate(schema,corpus)).toBe(true);
  for(const row of corpus.census){
   if(row.state!=="absent")writeFileSync(image,"private image");
   const handle=row.held?openSync(image,"r"):undefined;
   const control=routing.createRequestedIssuedResourceControlV1(routing.createIssuedResourceControlV1(original,"test:holder-"+row.state,12000),0,new AbortController().signal),run=repositoryImageCommandRunnerV1(control,directory,output);
   try{
   const oracle=spawnSync("lsof",["-F","pc","--",image],{encoding:"utf8"});
   expect(oracle.status).toBe(row.held?0:1);expect(!!oracle.stdout.trim()).toBe(row.held);
   expect(!!(await run("lsof",["-F","pc","--",image])).trim()).toBe(row.held);
   expect(await run(process.execPath,["-e","process.stdout.write('still open')"])).toBe("still open");
   }finally{if(handle!==undefined)closeSync(handle);}
  }
 }finally{rmSync(directory,{recursive:true,force:true});}
}),60_000);
