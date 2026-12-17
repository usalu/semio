import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {repositoryRustReclaimWaitDueV1} from "../🟦️.ts";
import cases from "../../📥️opening/♻️reset/🧪️tests/⌛️wait/pressure.json" with {type:"json"};
import policy from "../../🔣️policy.json" with {type:"json"};

test("measured Rust reclaim retains the authored threshold",()=>{const db=new Database(":memory:"),gib=2**30,rule=policy.elastic.rust;try{for(const row of cases){const input={hostFreeBytes:row.hostFreeGiB*gib,hostTotalBytes:row.hostTotalGiB*gib,mountedFreeBytes:row.mountedFreeGiB*gib,allocatedBytes:row.allocatedGiB*gib,usedBytes:row.usedGiB===null?undefined:row.usedGiB*gib},oracle=db.query("select $used is not null and (($mounted < $pressure and $allocated-$used >= $floor) or ($host < min($total,$tight) and $allocated-$used >= $floor/8)) due").get({$used:input.usedBytes??null,$mounted:input.mountedFreeBytes,$pressure:rule.pressureFreeBytes,$allocated:input.allocatedBytes,$floor:rule.reclaimFloorBytes,$host:input.hostFreeBytes,$total:input.hostTotalBytes,$tight:rule.reclaimTightHostFreeBytes}) as {due:number};expect(repositoryRustReclaimWaitDueV1(input),row.id).toBe(Boolean(oracle.due));expect(Boolean(oracle.due)).toBe(row.due);}}finally{db.close();}});
