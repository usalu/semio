import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import isEqual from "lodash/isEqual.js";
const fixture=JSON.parse(readFileSync(new URL("./stock-text-source-recovery.json",import.meta.url),"utf8"));
const {cases}=fixture;
function oracle(events){let phase="idle", deliveries=0,recoveries=0,returns=0,chargedBytes=0,terminal=false,refused=false;for(const event of events){const [op,n]=event.split(":");if(op==="arm"&&phase==="idle")phase="armed";else if(op==="deliver"&&phase==="armed"){phase="inbox";deliveries++;chargedBytes=Number(n);}else if(op==="cancel"&&phase==="armed"){phase="closed";returns++;terminal=true;}else if(op==="cancel"&&phase==="inbox")phase="recover";else if(op==="recover"&&phase==="recover"&&Number(n)===chargedBytes){phase="recovered";recoveries++;}else if(op==="close"&&phase==="recovered"&&Number(n)===chargedBytes){phase="closed";returns++;terminal=true;}else{refused=true;break;}}return {deliveries,recoveries,returns,chargedBytes,terminal,...(refused?{refused:true}:{})};}
for(const c of cases){const actual=oracle(c.events);assert.ok(isEqual(actual,c.result),`${c.name}: ${JSON.stringify(actual)}`)}
for(const row of fixture.loanSelection) assert.ok(isEqual(row.loan,row.requiresOriginal), row.phase);
console.log(`lodash independent transition oracle: ${cases.length} custody cases passed`);
