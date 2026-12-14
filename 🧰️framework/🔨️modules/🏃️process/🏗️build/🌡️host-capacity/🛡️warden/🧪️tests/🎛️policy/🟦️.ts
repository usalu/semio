import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import type {HostWardenPolicyV1} from "../../🟦️.ts";
import type {HostWardenLoopOptionsV1} from "../../🔁️loop/🟦️.ts";

/** 🎛️ The policy the tests of the warden run under: the numbers of the schema `Policy` and the free-memory floor of the capacity gate written out (20 % of the physical memory), so a test never reads the policy of a product.
 * @see ../../🧬️schema/🔣️.json */
export const TEST_WARDEN_POLICY_V1:HostWardenPolicyV1=Object.freeze({...schema.definitions.Policy.const,memoryLowAvailableBasisPoints:2000});

/** 🚪️ The front doors of a light command of `repo` the tests treat as no unadmitted tree: a door that captures its source snapshot before the command it spawns asks the gate for a grant of its own. */
export const TEST_WARDEN_DOORS_V1:readonly string[]=Object.freeze(["(?:^|\\s)--semio-role=door\\s+repo\\s+(?:leases|capacity|fleet|scheduler|test-file|test-rust|typecheck|land|stage|limits|test)(?:\\s|$)"]);

/** 🧰️ What every loop run of a test is told besides its ports: the test policy and the test doors, never the defaults of a product.
 * @see ../../🔁️loop/🟦️.ts (`HostWardenLoopOptionsV1`) */
export const TEST_WARDEN_INPUT_V1:Pick<HostWardenLoopOptionsV1,"policy"|"doors">=Object.freeze({policy:TEST_WARDEN_POLICY_V1,doors:TEST_WARDEN_DOORS_V1});