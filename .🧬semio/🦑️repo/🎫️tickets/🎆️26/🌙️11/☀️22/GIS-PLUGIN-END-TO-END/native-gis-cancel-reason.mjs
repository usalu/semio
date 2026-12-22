import { readFileSync } from "node:fs";
const schema=JSON.parse(readFileSync(new URL("../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧬️cancel-diagnostic.json",import.meta.url),"utf8"));
export function nativeGisCancelReason(line){
 if(!line.startsWith(schema.framePrefix))return null;
 try{const row=JSON.parse(line.slice(schema.framePrefix.length));return row&&typeof row==="object"&&Object.keys(row).sort().join(",")==="event,reason"&&row.event===schema.event&&typeof row.reason==="string"&&schema.enum.includes(row.reason)?row.reason:null;}catch{return null;}
}
