import {readFileSync,writeFileSync} from "node:fs";
import {readHostCapacityPolicyV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/../📏️decision/🟦️.ts";
import {sqliteHostOracleV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🔮️sqlite/🟦️.ts";
const path="/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧫️fixtures/🔣️.json",raw=readFileSync(path,"utf8"),fixture=JSON.parse(raw),policy=readHostCapacityPolicyV1(fixture.policy),pinned=readHostCapacityPolicyV1({...fixture.policy,gates:{...fixture.policy.gates,cargo:{...fixture.policy.gates.cargo,megabytes:32768}}} as never);
let changed=0;const reasons:Record<string,number>={};
for(const key of ["corpus","rampCorpus"]){
 for(const item of fixture[key]){
  const next=JSON.parse(JSON.stringify(sqliteHostOracleV1(key==="rampCorpus"?pinned:policy,item)));
  if(JSON.stringify(next)!==JSON.stringify(item.expect)){changed++;item.expect.decisions.forEach((d:any,i:number)=>{const n=next.decisions[i];if(n&&JSON.stringify(n)!==JSON.stringify(d)){const k=key+" "+d.verdict+"/"+d.reason+" -> "+n.verdict+"/"+n.reason;reasons[k]=(reasons[k]??0)+1;}});item.expect=next;}
 }
}
console.log("CHANGED",changed,JSON.stringify(reasons));
if(process.argv[2]==="write")writeFileSync(path,JSON.stringify(fixture,null,2)+(raw.endsWith("\n")?"\n":""));
