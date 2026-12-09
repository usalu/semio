import {readFileSync} from "node:fs";
import assert from "node:assert/strict";
const cases=JSON.parse(readFileSync(new URL("./warden-recovery-fixture.json",import.meta.url),"utf8"));
for(const row of cases){
 let result="alert";
 if(row.owner==="live-exact"&&row.heartbeat==="fresh"&&row.firstTick)result="observe";
 else if((row.owner==="none"||row.owner==="dead-exact")&&row.generation==="verified")result="recover-under-gate";
 assert.equal(result,row.expected,row.case);
}
console.log(`recovery model: ${cases.length} cases passed`);
