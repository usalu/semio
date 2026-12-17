import {strict as assert} from "node:assert";
import {withSealedPromotionCapacityV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔁️promoter/🎟️capacity/🟦️.ts";
import {sealedPolicyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🎛️control/🟦️.ts";
import {readGrants, hostCapacityDirectoryV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";

const policy=BUILD_HOST_CAPACITY_POLICY_V1;
const environment={...process.env};
delete environment.SEMIO_HOST_CAPACITY_GRANT;
delete environment.SEMIO_HOST_CAPACITY_PLAN;
const directory=hostCapacityDirectoryV1(environment);
const read=()=>readGrants(directory,Date.now(),policy,undefined,undefined,false);
const id=await withSealedPromotionCapacityV1(environment,line=>process.stderr.write(line),AbortSignal.timeout(60000),async admitted=>{
 const id=admitted.SEMIO_HOST_CAPACITY_GRANT;
 assert.ok(id);
 const grant=read().find(entry=>entry.id===id);
 assert.ok(grant);
 assert.equal(grant.reservedMegabytes,sealedPolicyV1.promotion.verify.stageMegabytes);
 assert.equal(grant.retainReservation,true);
 console.log(`Tooling capture entered under a retained ${grant.reservedMegabytes} MiB host grant`);
 return id;
});
assert.ok(!read().some(entry=>entry.id===id));
console.log("Tooling capture returned its host grant");
