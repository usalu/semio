import {expect,test} from "bun:test";
import {spawn} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync,existsSync} from "node:fs";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {nativeRepoLayoutV1} from "../../../../../../💻️client/🔌️mcp/📥️installation/✅️verification/🟨️.mjs";
import {readyWrapperDiskDeferredV1} from "../disk-warden.ts";
import {hostWardenDirectoryV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";

const generated=join(process.cwd(),".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️27/PREVENT-OUT-OF-APPLICATION-MEMORY-PAUSES-ON-LOW-RESOURCE-MACHINES/🗑️generated");
const installed=(()=>{try{const layout=nativeRepoLayoutV1(process.platform,process.env.HOME??"",process.env.LOCALAPPDATA??"");return existsSync(layout.executable)&&existsSync(join(layout.root,"current.json"));}catch{return false;}})();
test.skipIf(!installed)("authenticated background launch waits without a child and records its deadline",async()=>{
 mkdirSync(generated,{recursive:true});const root=mkdtempSync(join(generated,"wd-"));
 try{
  const home=process.env.HOME!,local=process.env.LOCALAPPDATA??"",layout=nativeRepoLayoutV1(process.platform,home,local),dir=join(root,"f","ready"),record=join(dir,"running.json"),exit=join(dir,"exit.json"),started=join(root,"started"),capacity=join(root,"capacity"),warden=hostWardenDirectoryV1(capacity);
  for(const path of [dir,warden])mkdirSync(path,{recursive:true});
  expect(existsSync(layout.executable)).toBe(true);expect(existsSync(join(layout.root,"current.json"))).toBe(true);writeFileSync(join(root,"f","native-bootstrap.done"),"ready");writeFileSync(join(dir,"state.json"),JSON.stringify({readyMs:Date.now()-1}));
  writeFileSync(join(warden,"disk-watermark.json"),JSON.stringify({version:1,atMs:Date.now(),pid:1,mode:"enforce",enabled:true,platform:process.platform,source:"default",level:"hard",gc:{state:"idle"},counters:{started:0,escalated:0,cancelled:0,failed:0,futile:0}}));
  const evidence={stage:"repo-mcp",green:true,workspace:false,record,now:Date.now(),environment:{...process.env,SEMIO_HOST_CAPACITY_DIRECTORY:capacity},platform:process.platform,home,stateName:"state.json",markerName:"native-bootstrap.done"};
  expect(readyWrapperDiskDeferredV1(evidence)).toBe(true);
  expect(readyWrapperDiskDeferredV1({...evidence,now:evidence.now+31000})).toBe(false);
  expect(readyWrapperDiskDeferredV1({...evidence,now:evidence.now-1000})).toBe(false);
  writeFileSync(join(dir,"state.json"),JSON.stringify({readyMs:null}));expect(readyWrapperDiskDeferredV1(evidence)).toBe(false);writeFileSync(join(dir,"state.json"),JSON.stringify({readyMs:evidence.now-1}));
  const wrapper=fileURLToPath(new URL("../🏃️wrapper/🟦️.ts",import.meta.url)),deadline=Date.now()+1500;
  const child=spawn(process.execPath,[wrapper,`--launch-record=${record}`,`--deadline=${deadline}`,exit,process.execPath,"-e",`require('node:fs').writeFileSync(${JSON.stringify(started)},'started')`],{env:{...process.env,HOME:home,LOCALAPPDATA:local,SEMIO_HOST_CAPACITY_DIRECTORY:capacity},stdio:"ignore"});
  writeFileSync(record,JSON.stringify({pid:child.pid,exitFile:exit,stage:"repo-mcp",launch:{version:1}}));
  const code=await new Promise<number|null>((resolve,reject)=>{child.on("error",reject);child.on("close",resolve)});
  expect(code).toBe(0);expect(existsSync(started)).toBe(false);expect(JSON.parse(readFileSync(exit,"utf8"))).toMatchObject({exit:null,signal:"SIGTERM",spawnFailed:false,sent:[{signal:"SIGTERM",reason:"deadline"}]});
  const cancelExit=join(dir,"cancel-exit.json"),cancel=spawn(process.execPath,[wrapper,`--launch-record=${record}`,`--deadline=${Date.now()+10000}`,cancelExit,process.execPath,"-e",`require('node:fs').writeFileSync(${JSON.stringify(started)},'started')`],{env:{...process.env,HOME:home,LOCALAPPDATA:local,SEMIO_HOST_CAPACITY_DIRECTORY:capacity},stdio:["ignore","pipe","pipe"]});
  writeFileSync(record,JSON.stringify({pid:cancel.pid,exitFile:cancelExit,stage:"repo-mcp",launch:{version:1}}));
  const stopped=new Promise<number|null>((resolve,reject)=>{cancel.on("error",reject);cancel.on("close",resolve)});
  await new Promise<void>((resolve,reject)=>{cancel.stdout!.once("data",()=>resolve());cancel.once("error",reject)});cancel.kill("SIGTERM");
  expect(await stopped).toBe(0);expect(existsSync(started)).toBe(false);expect(JSON.parse(readFileSync(cancelExit,"utf8"))).toMatchObject({exit:null,signal:"SIGTERM",spawnFailed:false,received:[{signal:"SIGTERM"}]});
 }finally{rmSync(root,{recursive:true,force:true});}
},10000);

test.skipIf(process.platform==="win32")("cancellation while launch record is absent writes one exit receipt without starting the child",async()=>{
 mkdirSync(generated,{recursive:true});const root=mkdtempSync(join(generated,"wc-"));
 try{
  const wrapper=fileURLToPath(new URL("../🏃️wrapper/🟦️.ts",import.meta.url)),record=join(root,"missing.json"),exit=join(root,"exit.json"),started=join(root,"started");
  const child=spawn(process.execPath,[wrapper,`--launch-record=${record}`,`--deadline=${Date.now()+10000}`,exit,process.execPath,"-e",`require('node:fs').writeFileSync(${JSON.stringify(started)},'started')`],{stdio:"ignore"});
  const stopped=new Promise<number|null>((resolve,reject)=>{child.on("error",reject);child.on("close",resolve)});
  await Bun.sleep(1000);expect(child.exitCode).toBeNull();child.kill("SIGTERM");expect(await stopped).toBe(0);
  const result=JSON.parse(readFileSync(exit,"utf8"));expect(result).toMatchObject({exit:null,signal:"SIGTERM",spawnFailed:false,received:[{signal:"SIGTERM"}]});expect(result.received).toHaveLength(1);expect(existsSync(started)).toBe(false);expect(existsSync(exit+".tmp")).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});}
},15000);

test("deadline while launch record is absent writes the deadline receipt",async()=>{
 mkdirSync(generated,{recursive:true});const root=mkdtempSync(join(generated,"we-"));
 try{
  const wrapper=fileURLToPath(new URL("../🏃️wrapper/🟦️.ts",import.meta.url)),record=join(root,"missing.json"),exit=join(root,"exit.json"),started=join(root,"started");
  const child=spawn(process.execPath,[wrapper,`--launch-record=${record}`,`--deadline=${Date.now()+900}`,exit,process.execPath,"-e",`require('node:fs').writeFileSync(${JSON.stringify(started)},'started')`],{stdio:"ignore"});
  const code=await new Promise<number|null>((resolve,reject)=>{child.on("error",reject);child.on("close",resolve)});expect(code).toBe(0);expect(existsSync(started)).toBe(false);expect(JSON.parse(readFileSync(exit,"utf8"))).toMatchObject({exit:null,signal:"SIGTERM",spawnFailed:false,sent:[{signal:"SIGTERM",reason:"deadline"}]});expect(existsSync(exit+".tmp")).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});}
},15000);
