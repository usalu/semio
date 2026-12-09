import {readFileSync,mkdtempSync,mkdirSync,writeFileSync,rmSync} from "node:fs";
import {dirname,resolve,join} from "node:path";
import {pathToFileURL,fileURLToPath} from "node:url";
import {createRequire} from "node:module";
import assert from "node:assert/strict";

const livePath="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts",live=readFileSync(livePath,"utf8"),applied=live.includes("export function readyForegroundDeferV1(");
const patch=applied?[]:readFileSync(new URL("./ready-foreground-fairness.patch",import.meta.url),"utf8").split("\n");let i=0,staged=new Map(applied?[[livePath,live]]:[]);
while(i<patch.length){
 if(!patch[i].startsWith("--- a/")){i++;continue;}
 const path=patch[i].slice(6),original=readFileSync(path,"utf8").split("\n");i+=2;let pos=0,out=[];
 while(i<patch.length&&!patch[i].startsWith("--- a/")){
  const h=patch[i].match(/^@@ -(\d+)(?:,\d+)? \+(\d+)(?:,\d+)? @@/);if(!h){i++;continue;}
  const target=Number(h[1])-1;out.push(...original.slice(pos,target));pos=target;i++;
  while(i<patch.length&&!patch[i].startsWith("@@ ")&&!patch[i].startsWith("--- a/")){
   const line=patch[i++];if(line.startsWith(" ")){assert.equal(original[pos],line.slice(1));out.push(original[pos++]);}else if(line.startsWith("-")){assert.equal(original[pos++],line.slice(1));}else if(line.startsWith("+"))out.push(line.slice(1));
  }
 }
 out.push(...original.slice(pos));staged.set(path,out.join("\n"));
}
assert.equal(staged.size,1);
const source=[...staged].find(([name])=>name.endsWith("/🟦️.ts"))[1];
new Bun.Transpiler({loader:"ts"}).transformSync(source);
function functionOf(name){const start=source.indexOf("export function "+name+"("),end=source.indexOf("\n}",start)+2;assert.ok(start>=0&&end>start);return source.slice(start,end);}
const prelude='const P={idlePollMilliseconds:100,observePollMilliseconds:100,memoryPollMilliseconds:100,refreshMaximumAgeMilliseconds:604800000};const READY_HERD_POLICY_V1={pollMilliseconds:100};const readyStaleIndexV1=(stages,done,repo)=>{const index=stages.findIndex(stage=>done[stage.name]!==stage.digest);return index<0||!repo?0:index;};const readySourceRetryV1=()=>0;\n';
const code=prelude+["readyAgedWaiterV1","readyForegroundDeferV1","readyDecideV1"].map(functionOf).join("\n");
const mod=await import("data:text/javascript;base64,"+Buffer.from(new Bun.Transpiler({loader:"ts"}).transformSync(code)).toString("base64"));
const cases=JSON.parse(readFileSync(new URL("./ready-foreground-fairness.json",import.meta.url),"utf8"));
for(const row of cases){
 const now=1000000000,waiters=row.waitAge===null?[]:[{request:{priority:row.priority,quiet:row.quiet,elastic:row.elastic,install:row.install},grow:row.grow,upgrade:row.upgrade,arrivedAtMs:now-row.waitAge}];
 const waiting=mod.readyAgedWaiterV1(waiters,now,300000),foregroundBusy=mod.readyForegroundDeferV1({installed:row.installed,marker:row.marker,readyMs:row.readyAge===null?null:now-row.readyAge,now,installStage:row.installStage,staleLauncher:row.staleLauncher,inflight:row.inflight,waiting,startedMs:now-row.deferElapsed,maximum:300000});
 const answer=mod.readyDecideV1({server:false,digest:"new",stages:[{name:"repo-mcp",digest:"new"}],done:{"repo-mcp":"old"},marker:row.marker,repo:row.installed,human:false,lease:"free",inflight:row.inflight?"repo-mcp":null,memoryOk:row.memoryOk,foregroundBusy,failure:null,now});
 const actual=answer.action==="wait"&&answer.code===null&&foregroundBusy?"defer":answer.code==="memory-low"?"memory":row.inflight&&answer.action==="run"?"adopt":answer.action;
 assert.equal(actual,row.expected,row.name);
}
const sourcePath=[...staged].find(([name])=>name.endsWith("/🟦️.ts"))[0],absolute=resolve(sourcePath),base=dirname(absolute),require=createRequire(absolute);
let mounted=source;
mounted=mounted.replace(/(from\s*["']|import\(["'])([^"']+)(["'])/gu,(all,prefix,name,quote)=>{const target=name.startsWith(".")?resolve(base,name):name.startsWith("@")?require.resolve(name):undefined;return target?prefix+pathToFileURL(target).href+quote:all;}).replaceAll("import.meta.dir",JSON.stringify(base)).replaceAll("import.meta.url",JSON.stringify(pathToFileURL(absolute).href));
let whole;try{whole=await import("data:text/javascript;base64,"+Buffer.from(new Bun.Transpiler({loader:"ts"}).transformSync(mounted)).toString("base64"));}catch(error){throw Error(String(error.message).split(" from '")[0]);}
const abort=new AbortController(),updates=[],said=[];let calls=0;
const state={...whole.emptyReadyStateV1(),readyMs:999999900,stages:{native:{digest:"native",doneMs:1}}};
const stages=[{name:"native",kind:"bootstrap",arguments:[],timeoutMilliseconds:1000,inputs:[],bootstrapInput:false},{name:"repo-mcp",kind:"repo",arguments:[],timeoutMilliseconds:1000,inputs:[],bootstrapInput:false,installsBinary:true}];
const ports={server:false,now:()=>1000000000,jitter:0,cores:4,stages,digests:async()=>({digest:"overall",stages:[{name:"native",digest:"native"},{name:"repo-mcp",digest:"new"}]}),state:{read:()=>state,write:()=>{}},marker:{exists:()=>true,write:()=>{}},repoPresent:()=>true,generation:()=>"a".repeat(64),human:()=>false,foregroundBusy:()=>true,memory:()=>({ok:true,availableMegabytes:8192}),lease:{peek:()=>"free",release:()=>{}},status:{update:value=>{updates.push(value);if(value.state==="waiting")abort.abort();}},sleep:async()=>abort.abort(),say:line=>said.push(line),run:async()=>{calls++;throw Error("should not start stage");}};
await whole.runReadyV1(ports,abort.signal);
assert.equal(calls,0);assert.ok(updates.some(value=>value.state==="waiting"),JSON.stringify(updates));assert.ok(said.some(line=>line.includes("older managed request")));
const eventual=new AbortController();let clock=1000000000,started=0,waits=0;
await whole.runReadyV1({...ports,now:()=>clock,lease:{peek:()=>"free",acquire:()=>"own",renew:()=>{},release:()=>{}},status:{update:value=>{if(value.state==="waiting")waits++;}},sleep:async()=>{clock+=150000;},run:async()=>{started++;eventual.abort();return{exit:0,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:false,startedMs:clock,peakMegabytes:null,tail:[]};}},eventual.signal);
assert.equal(started,1);assert.ok(waits>=2);assert.ok(clock>=1000300000);
const capacityBase=resolve("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity"),status=await import(pathToFileURL(join(capacityBase,"🎫️gate/📖️status/🟦️.ts")).href),identity=await import(pathToFileURL(resolve("🧰️framework/🔨️modules/🏃️process/🔖️identity/🟦️.ts")).href);
const build=JSON.parse(readFileSync("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json","utf8")).hostCapacity,dir=mkdtempSync(fileURLToPath(new URL("./🗑️generated/fair-queue-",import.meta.url)));
try{
 const now=Date.now(),start=identity.readProcessStartV1(process.pid,process.platform);assert.equal(typeof start,"number");mkdirSync(join(dir,"queue"));
 const waiter={arrivedAtMs:now-400000,pid:process.pid,startMs:start,request:{id:"fixture-queue-123",operation:"command",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:0,perJobMegabytes:3072,cpuPerJob:1}};
 writeFileSync(join(dir,"queue","live.json"),JSON.stringify(waiter));writeFileSync(join(dir,"queue","dead.json"),JSON.stringify({...waiter,pid:99999999}));writeFileSync(join(dir,"queue","bad.json"),"{");
 const rows=status.readWaiters(dir,now,build,undefined,false);assert.equal(rows.length,1);assert.equal(mod.readyAgedWaiterV1(rows,now,build.wait.agingMilliseconds),true);
}finally{rmSync(dir,{recursive:true,force:true});}
console.log(`staged readiness fairness: ${cases.length} cases, mounted pre-start loop and real live-waiter reader passed`);
