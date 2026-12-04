import {join} from "node:path";
import {readFileSync} from "node:fs";
import {pathToFileURL} from "node:url";
const root=process.cwd();
const src=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const load=async path=>import(pathToFileURL(join(src,path)).href);
const {readFleetMachineV1}=await load("🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts");
const {fleetWorkerDiskV1}=await load("🚢️fleet-status/💽️worker-disk/🟦️.ts");
const dir=join(readFleetMachineV1(root).storeRoot,"v1","origins","g1-m05");
function record(file){try{return JSON.parse(readFileSync(join(dir,file),"utf8"));}catch{return {}}}
const ready=record("ready.json");
const lines=(ready.tail??[]).filter(s=>typeof s==="string"&&/free|guard|disk|volume/i.test(s)&&!/https?:|token|key=/i.test(s));
console.log(JSON.stringify({state:ready.state,stage:ready.stage,reason:ready.refusal?.code,tail:lines.slice(-5).map(s=>s.slice(0,350)),disk:fleetWorkerDiskV1(record("partitions.json"),Date.now())},null,2));
