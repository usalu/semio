import {join} from "node:path";
import {pathToFileURL} from "node:url";
const root=process.cwd();
const reader=await import(pathToFileURL(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/📥️readers/🟦️.ts")).href);
const selected=["workers","fleet","rates","memory"], context={root,environment:process.env,language:"en",now:Date.now}, begin=performance.now();
const readers=Object.fromEntries(selected.map(id=>[id,c=>reader.FLEET_READERS_V1[id]({...c,publish:value=>{console.log(JSON.stringify({id,at:Math.round(performance.now()-begin),partial:Object.keys(value),origins:value.workers?.rows.map(r=>r.origin)}));c.publish(value);}})]));
const result=await reader.collectFleetFactsV1(context,readers,undefined,selected);
console.log(JSON.stringify({ms:Math.round(performance.now()-begin),sources:result.sources,worker:result.workers?.rows.find(r=>r.origin==="g1-m05")},null,2));
