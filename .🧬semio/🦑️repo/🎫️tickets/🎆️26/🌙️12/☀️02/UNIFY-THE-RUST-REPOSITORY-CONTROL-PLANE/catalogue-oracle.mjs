import { pathToFileURL } from "node:url";
import {resolve} from "node:path";
import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
const base=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📏️incremental");
const inc=await import(pathToFileURL(base+"/🟦️.ts"));
const con=await import(pathToFileURL(base+"/🤝️concurrent/🟦️.ts"));
const scenarios=JSON.parse(readFileSync(base+"/📋️scenarios/🔣️.json"));
const workloads=JSON.parse(readFileSync(base+"/🤝️concurrent/🎬️workloads/🔣️.json"));
const result=[];
for(const operation of ["incremental","concurrency"]) for(const lang of ["en","de"]) for(const json of [false,true]) {
 const args=[operation,"list","--lang="+lang,...json?["--json"]:[]];
 const output=operation==="incremental"?inc.renderIncrementalScenariosV1(scenarios,lang):json?JSON.stringify(workloads.workloads.map(({id,criteria,sessions})=>({id,criteria,sessions:sessions.map(({id,group})=>({id,group}))})),null,2):con.renderConcurrentWorkloadsV1(workloads,lang);
 result.push({id:operation+"-"+lang+(json?"-json":""),args,sha256:createHash("sha256").update(output+"\n").digest("hex")});
}
console.log(JSON.stringify(result));
