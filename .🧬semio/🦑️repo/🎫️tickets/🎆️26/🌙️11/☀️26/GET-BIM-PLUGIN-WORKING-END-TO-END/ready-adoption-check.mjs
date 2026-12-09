import {readFileSync} from "node:fs";
import assert from "node:assert/strict";

const file="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts";
let source=readFileSync(file,"utf8"),line=' if(input.yield===true&&stale>=0&&input.repo)return act("idle",-1,null,P.idlePollMilliseconds);\n',anchor=' if(input.inflight!==null)return act("run",index,null,0);\n';
assert.equal(source.split(line).length,2);assert.equal(source.split(anchor).length,2);
const previous=source;
source=source.replace(line,"").replace(anchor,anchor+line);
const start=source.indexOf("export function readyDecideV1("),end=source.indexOf("\n}\n",start)+2;
assert.ok(start>=0&&end>start);
const code='const P={idlePollMilliseconds:100,observePollMilliseconds:100,memoryPollMilliseconds:100};const READY_HERD_POLICY_V1={pollMilliseconds:100};const readyStaleIndexV1=(stages,done,repo)=>{const index=stages.findIndex(stage=>done[stage.name]!==stage.digest);return index<0||!repo?0:index;};const readySourceRetryV1=()=>0;\n'+source.slice(start,end);
const transpiled=new Bun.Transpiler({loader:"ts"}).transformSync(code),module=await import("data:text/javascript;base64,"+Buffer.from(transpiled).toString("base64"));
const cases=JSON.parse(readFileSync(new URL("./ready-adoption-order.json",import.meta.url),"utf8"));
const oldStart=previous.indexOf("export function readyDecideV1("),oldEnd=previous.indexOf("\n}\n",oldStart)+2;
const oldCode=code.slice(0,code.indexOf("export function readyDecideV1("))+previous.slice(oldStart,oldEnd);
const old=await import("data:text/javascript;base64,"+Buffer.from(new Bun.Transpiler({loader:"ts"}).transformSync(oldCode)).toString("base64"));
assert.equal(old.readyDecideV1({server:false,digest:"new",stages:[{name:"native",digest:"new"}],done:{native:"old"},marker:true,repo:true,human:false,yield:true,lease:"free",inflight:"native",memoryOk:true,failure:null,now:1}).action,"idle");
for(const row of cases){const input={server:row.server,digest:"new",stages:[{name:"native",digest:"new"}],done:{native:row.stale?"old":"new"},marker:row.marker,repo:row.repo,human:row.human,yield:row.yielding,lease:row.lease,inflight:row.inflight,memoryOk:true,failure:null,now:1};assert.equal(module.readyDecideV1(input).action,row.expected,row.name);}
console.log(`staged readiness decision: ${cases.length} cases passed`);
