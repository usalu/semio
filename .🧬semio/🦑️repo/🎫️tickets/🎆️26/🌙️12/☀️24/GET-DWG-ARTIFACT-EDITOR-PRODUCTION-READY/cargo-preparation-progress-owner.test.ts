import {strict as assert} from "node:assert";
import {resolve,dirname} from "node:path";
import {pathToFileURL} from "node:url";
import {parsePatch,applyPatch} from "diff";
const root=process.cwd();
const capturePath="🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/📥️capture/🟦️.ts";
const patchPath=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️24/GET-DWG-ARTIFACT-EDITOR-PRODUCTION-READY/cargo-preparation-progress-held.patch";
const entry=parsePatch(await Bun.file(patchPath).text()).find(row=>row.oldFileName===capturePath);
if(!entry)throw Error("Held capture patch missing");
const source=applyPatch(await Bun.file(capturePath).text(),entry);
if(source===false)throw Error("Held patch does not apply to current source");
const rewritten=source.replace(/(\bfrom\s*["'])(\.{1,2}\/[^"']+)(["'])/gu,(_,start,path,end)=>start+pathToFileURL(resolve(dirname(resolve(capturePath)),path)).href+end);
const js=new Bun.Transpiler({loader:"ts"}).transformSync(rewritten);
const held=await import("data:text/javascript;base64,"+Buffer.from(js).toString("base64"));
const routing=await import(pathToFileURL(resolve("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts")).href);
const custody=await import(pathToFileURL(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/🟦️.ts")).href);
const original=await import(pathToFileURL(resolve(capturePath)).href);
const output={maximumBytes:4096,maximumLines:128};
await routing.receiveOrOpenScriptProcessInvocationV1(process.env,"held-progress-test",async invocation=>{
 const withControl=(f:(c:any)=>Promise<any>,signal?:AbortSignal)=>routing.withIssuedResourceControlV1(invocation,"held-progress",10000,f,signal);
 const run=(c:any,code:string,sink?:any,limits=output)=>held.captureOwnedCommandResultV1(process.execPath,["-e",code],root,{control:c,output:limits,...sink?{stderrProgress:sink}:{}});
 let seen="",first=false;
 await withControl(async c=>{
  const sink={write(text:string,done:(e?:Error)=>void){seen+=text;first=true;done();}};
  const pending=run(c,"process.stderr.write('step 1\\r');setTimeout(()=>{process.stderr.write('done\\n');process.exit(0)},400)",sink);
  await Bun.sleep(200);assert.equal(first,true,"CR progress before child exit");assert.equal(seen,"step 1\r");
  const result=await pending;assert.equal(result.stderr,"step 1\rdone\n");assert.equal(seen,result.stderr);assert.equal(result.status,0);
 });console.log("PASS progress before child exit");
 await withControl(async c=>{
  const record="[cargo-preparation-source-edit]"+JSON.stringify({version:1,reason:"bytes",path:resolve("Cargo.toml")})+"\n";
  const code="process.stdout.write('out');process.stderr.write("+JSON.stringify(record)+");process.exitCode=3";
  const plain=await original.captureOwnedCommandResultV1(process.execPath,["-e",code],root,{control:c,output});
  let seen="";const streamed=await run(c,code,{write(text:string,done:()=>void){seen+=text;done();}});
  assert.deepEqual(streamed,plain);assert.equal(seen,record);
  const a=custody.readCargoPreparationSourceEditV1(plain,root),b=custody.readCargoPreparationSourceEditV1(streamed,root);
  assert.ok(a);assert.ok(b);assert.equal(a.name,b.name);assert.equal(a.message,b.message);
 });console.log("PASS raw and typed source-edit failure equality");
 await withControl(async c=>{
  let released=false;const started=performance.now();
  const result=await run(c,"process.stderr.write('x')",{write(_text:string,done:()=>void){setTimeout(()=>{released=true;done();},160)}});
  assert.equal(result.status,0);assert.equal(released,true);assert.ok(performance.now()-started>=130);
 });console.log("PASS sink drained before result");
 await withControl(async c=>{
  const code="process.stderr.write('x'.repeat(100));";
  let a:any,b:any;try{await original.captureOwnedCommandResultV1(process.execPath,["-e",code],root,{control:c,output:{maximumBytes:32,maximumLines:4}})}catch(e){a=e}
  try{await run(c,code,{write(_text:string,done:()=>void){done()}},{maximumBytes:32,maximumLines:4})}catch(e){b=e}
  assert.ok(a);assert.ok(b);assert.deepEqual(a.cause,b.cause);
 });console.log("PASS same output-limit cause");
 await withControl(async c=>{
  const row='[script] {"owner":"semio:admission","command":"admission-wait","stage":"running","admissionWait":"open"}\n';
  const code="process.stderr.write("+JSON.stringify("ordinary\r\n"+row+"end")+")";let seen="";
  const actual=await run(c,code,{write(text:string,done:()=>void){seen+=text;done()}});
  const baseline=await original.captureOwnedCommandResultV1(process.execPath,["-e",code],root,{control:c,output});
  assert.deepEqual(actual,baseline);assert.equal(seen,actual.stderr);
 });console.log("PASS admission filtering and raw result parity");
 const cancel=new AbortController(),reason=Error("held cancellation");let cancellationObserved=false;
 await withControl(async c=>{
  const timer=setTimeout(()=>cancel.abort(reason),150);
  try{await run(c,"process.stderr.write('working\\r');setInterval(()=>{},1000)",{write(_text:string,done:()=>void){done()}});assert.fail("expected cancellation");}
  catch(e){assert.equal(e,reason);cancellationObserved=true;}finally{clearTimeout(timer);}
 },cancel.signal).catch(e=>{if(e!==reason)throw e;});
 assert.equal(cancellationObserved,true);console.log("PASS original cancellation reason");
});

const sinkFailure=Error("sink failed");let failure:unknown;
try{await routing.receiveOrOpenScriptProcessInvocationV1(process.env,"held-sink-failure",async invocation=>routing.withIssuedResourceControlV1(invocation,"held-sink-failure",10000,async control=>held.captureOwnedCommandResultV1(process.execPath,["-e","process.stderr.write('x');setInterval(()=>{},1000)"],root,{control,output,stderrProgress:{write(_text:string,done:(e:Error)=>void){done(sinkFailure)}}})));}catch(e){failure=e;}
assert.equal(failure,sinkFailure);console.log("PASS sink failure stops owned child");
