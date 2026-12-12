import buildPolicy from "../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};
import {readHostCapacityPolicyV1} from "../../../📏️decision/🟦️.ts";
import {hostWardenMemoryPolicyV1} from "../../🟦️.ts";
import {REPO_LIGHT_WARDEN_DOORS_V1} from "../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/🛡️warden/🟦️.ts";

export const TEST_HOST_POLICY_V1=readHostCapacityPolicyV1(buildPolicy.hostCapacity);
export const TEST_WARDEN_POLICY_V1=hostWardenMemoryPolicyV1(TEST_HOST_POLICY_V1);
export const TEST_WARDEN_DOORS_V1=REPO_LIGHT_WARDEN_DOORS_V1;
export const TEST_WARDEN_INPUT_V1={hostPolicy:TEST_HOST_POLICY_V1,lightDoors:TEST_WARDEN_DOORS_V1};
