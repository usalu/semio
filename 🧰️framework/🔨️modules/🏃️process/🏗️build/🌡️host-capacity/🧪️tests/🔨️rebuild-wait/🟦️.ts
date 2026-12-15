/** 🔨️ Contract: whether the host carries the whole reservation of a serving grant again (the question a holder asks while a rebuild marker waits) is the decision of the grant quoted as an upgrade to its whole reservation; the Rust decision (`rebuild_carries`) reads the same vectors. `gen.ts` writes the vectors from this function.
 * @see ./🔣️.json
 * @see ./🦀️.rs */
import {expect,test} from "bun:test";
import buildPolicy from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};
import {hostRebuildCarriesV1,readHostCapacityPolicyV1} from "../../🟦️.ts";
import fixture from "./🔣️.json";

test("a serving grant is carried again exactly where the decision of the shipped policy (ladder rules merged) admits its quote, as the shared vectors say",()=>{
 const policy=readHostCapacityPolicyV1(buildPolicy.hostCapacity as never);
 for(const row of fixture.cases)expect(hostRebuildCarriesV1(policy,row.host as never,row.grant as never,row.ledger as never,row.waiters as never,fixture.nowMs),row.name).toBe(row.carries);
 expect(fixture.cases.some(row=>row.carries)&&fixture.cases.some(row=>!row.carries)).toBe(true);
});
