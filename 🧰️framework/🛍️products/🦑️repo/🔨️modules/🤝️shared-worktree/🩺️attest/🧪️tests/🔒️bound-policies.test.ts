import {expect,test} from "bun:test";
import readySchema from "../../../📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧬️schema/🔣️.json" with {type:"json"};
import treeSchema from "../../../📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🌲️process-tree/🧬️schema/🔣️.json" with {type:"json"};
import storageKitSchema from "../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🩺️storagekit/🧬️schema/🔣️.json" with {type:"json"};
import applyStallSchema from "../../🔁️replica/🐕️apply-stall/🧬️schema/🔣️.json" with {type:"json"};
import gitSchema from "../../🌿️git/🧬️schema/🔣️.json" with {type:"json"};
import {ATTEST_NEIGHBOUR_POLICY_V1} from "../🟦️.ts";
import {READINESS_POLICY_V1} from "../🚦️readiness/🟦️.ts";

/** 📌️ Contract: the policies bound into the attestation code equal the schemas of the neighbour modules they were taken from, so the code never has to read those schemas while it loads.
 * @see ../🟦️.ts `ATTEST_NEIGHBOUR_POLICY_V1`
 * @see ../🚦️readiness/🟦️.ts `READINESS_POLICY_V1` */
test("the neighbour policy bound into the attestation equals the schemas of the apply stall, the storagekit probe and the git stage observation",()=>{
 expect<unknown>(ATTEST_NEIGHBOUR_POLICY_V1.applyStallFailureKind).toBe(applyStallSchema.definitions.Policy.const.failureKind);
 expect<unknown>(ATTEST_NEIGHBOUR_POLICY_V1.applyStallReportMilliseconds).toBe(applyStallSchema.definitions.Policy.const.reportMs);
 expect<unknown>(ATTEST_NEIGHBOUR_POLICY_V1.storageKitFailureKind).toBe(storageKitSchema.definitions.Protocol.const.failureKind);
 expect<unknown>(ATTEST_NEIGHBOUR_POLICY_V1.storageKitWarnMilliseconds).toBe(storageKitSchema.definitions.Protocol.const.warnMilliseconds);
 expect<unknown>([...ATTEST_NEIGHBOUR_POLICY_V1.stageObservationKinds]).toEqual(gitSchema.definitions.StageObservation.enum);
});

test("the readiness policy bound into the code equals the ready schemas",()=>{
 expect<unknown>(READINESS_POLICY_V1.statusName).toBe(readySchema.definitions.Policy.const.statusName);
 expect<unknown>(READINESS_POLICY_V1.foregroundFreshMilliseconds).toBe(treeSchema.definitions.Policy.const.foregroundFreshMilliseconds);
});
