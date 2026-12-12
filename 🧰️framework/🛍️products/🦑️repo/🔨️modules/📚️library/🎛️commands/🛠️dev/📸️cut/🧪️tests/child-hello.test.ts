import {expect,test} from "bun:test";
import {createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {withOwnedResidentCommandChannelV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {readPlaygroundChildHelloV1} from "../🟦️.ts";

test("early child exit reports its bounded stderr before refusing the missing hello",async()=>{
 let stderr="";
 const sink={write(text:string,done:(error?:Error|null)=>void){stderr+=text;done();}};
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:child-hello",maximumElapsedMilliseconds:10000},{},Date.now()),async invocation=>{
  const control=createIssuedResourceControlV1(invocation,"test:child-hello",5000);
  await expect(withOwnedResidentCommandChannelV1(process.execPath,["-e","process.stderr.write('fixture child failure\\n');process.exit(1)"],process.cwd(),{control,env:{},output:{maximumBytes:4096,maximumLines:32},sinks:{stdout:sink,stderr:sink}},channel=>readPlaygroundChildHelloV1(channel,control,sink).then(()=>{}))).rejects.toThrow();
 });
 expect(stderr).toContain("fixture child failure");
 expect(stderr).toContain('"reason":"eof"');
 expect(stderr).toContain('"status":1');
 expect(stderr).toContain('"stdoutBytes":0');
},15000);

test("oversized hello is classified without exposing child stdout",async()=>{
 let stderr="";
 const sink={write(text:string,done:(error?:Error|null)=>void){stderr+=text;done();}};
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:child-hello-size",maximumElapsedMilliseconds:10000},{},Date.now()),async invocation=>{
  const control=createIssuedResourceControlV1(invocation,"test:child-hello-size",5000);
  await expect(withOwnedResidentCommandChannelV1(process.execPath,["-e","process.stdout.write('x'.repeat(1500)+'\\n')"],process.cwd(),{control,env:{},output:{maximumBytes:4096,maximumLines:32},sinks:{stdout:sink,stderr:sink}},channel=>readPlaygroundChildHelloV1(channel,control,sink).then(()=>{}))).rejects.toThrow();
 });
 expect(stderr).toContain('"reason":"oversized"');
 expect(stderr).toContain('"stdoutBytes":1500');
 expect(stderr).not.toContain("x".repeat(32));
},15000);
