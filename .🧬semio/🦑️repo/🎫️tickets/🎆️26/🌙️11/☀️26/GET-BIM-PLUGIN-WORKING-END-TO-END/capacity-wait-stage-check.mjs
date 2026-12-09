import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import assert from "node:assert/strict";

const patch=readFileSync(new URL("./capacity-wait-diagnostics.patch",import.meta.url),"utf8").split("\n");
const transpiler=new Bun.Transpiler({loader:"ts"});let i=0,staged=new Map();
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
assert.equal(staged.size,5);
for(const [path,source] of staged){if(path.endsWith(".ts"))transpiler.transformSync(source);if(path.endsWith(".json"))JSON.parse(source);}
const [file,original]=[...staged].find(([path])=>path.endsWith("📏️decision/🟦️.ts"));
const absolute=resolve(file),base=dirname(absolute);let source=original;
const schema=JSON.parse([...staged].find(([path])=>path.endsWith("🧬️schema/🔣️.json"))[1]);
source=source.replace('import schema from "../🧬️schema/🔣️.json" with {type:"json"};',"const schema="+JSON.stringify(schema)+";");
source=source.replace(/(from\s*["']|import\(["'])(\.[^"']+)(["'])/gu,(_all,prefix,name,quote)=>prefix+pathToFileURL(resolve(base,name)).href+quote);
const moduleUrl="data:text/javascript;base64,"+Buffer.from(transpiler.transformSync(source)).toString("base64");
const decision=await import(moduleUrl);
const policy=JSON.parse(readFileSync("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json","utf8")).hostCapacity;
const host={totalMegabytes:16384,availableMegabytes:6683,compressedMegabytes:2456,swapUsedMegabytes:0,pressure:"normal",cores:8,load:0};
const ledger=[{id:"light",operation:"service",reservedMegabytes:320,observedMegabytes:320,admittedAtMs:0,cpu:1}];
assert.deepEqual(decision.hostWaitAdjustmentsV1(policy,host,ledger,[]),{lane:1728,pressure:1228});
assert.deepEqual(decision.hostWaitAdjustmentsV1({...policy,lightLane:undefined},host,[],[]),{lane:0,pressure:1228});
assert.deepEqual(decision.hostWaitAdjustmentsV1({...policy,memory:{...policy.memory,pressureCharge:undefined}},host,ledger,[]),{lane:1728,pressure:0});
const [gatePath,gateOriginal]=[...staged].find(([path])=>path.endsWith("🎫️gate/🟦️.ts"));
const gateBase=dirname(resolve(gatePath));let gateSource=gateOriginal.replaceAll('"../📏️decision/🟦️.ts"',JSON.stringify(moduleUrl));
gateSource=gateSource.replace(/(from\s*["']|import\(["'])(\.[^"']+)(["'])/gu,(_all,prefix,name,quote)=>prefix+pathToFileURL(resolve(gateBase,name)).href+quote);
gateSource=gateSource.replaceAll("import.meta.url",JSON.stringify(pathToFileURL(resolve(gatePath)).href));
let gate;try{gate=await import("data:text/javascript;base64,"+Buffer.from(transpiler.transformSync(gateSource)).toString("base64"));}catch(error){throw Error(String(error.message).split(" from ''")[0]);}
const request={id:"heavy",operation:"command",priority:"batch",fixedMegabytes:3072,perJobMegabytes:0,minimumJobs:1,preferredJobs:1,cpuPerJob:1};
const evaluation={floorMegabytes:3276,unrealizedMegabytes:0,headroomMegabytes:451,binding:"available",reachableMegabytes:10000,loadRoom:null,decisions:[{id:"heavy",verdict:"wait",reservedMegabytes:0,reason:"memory"}]};
const line=gate.hostWaitingLineV1("en",request,host,evaluation,1,1,policy,ledger,[],10000);
assert.match(line,/1728 MB kept for small requests/);assert.match(line,/1228 MB charged for memory pressure/);
assert.match(line,/451 MB spare/);
const german=gate.hostWaitingLineV1("de",request,host,evaluation,1,1,policy,ledger,[],10000);
assert.match(german,/1728 MB für kleine Anfragen vorbehalten/);assert.match(german,/1228 MB für Speicherdruck angerechnet/);
const ahead={...evaluation,decisions:[{id:"light",verdict:"admit",reservedMegabytes:256,reason:"light-lane"},...evaluation.decisions]};
assert.match(gate.hostWaitingLineV1("en",request,host,ahead,1,1,policy,ledger,[],10000),/451 MB spare/);
const budget={...evaluation,binding:"budget",headroomMegabytes:300};
assert.match(gate.hostWaitingLineV1("en",request,host,budget,1,1,policy,ledger,[],10000),/151 MB unavailable under the managed budget/);
console.log("staged TypeScript decision and renderer: mixed, light-ahead, budget, English and German cases passed; TypeScript and schema parse");
