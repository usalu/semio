import {readRemoteCachePolicyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🟦️.ts";
import {readRemoteExecutionPolicyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🟦️.ts";
import {fleetGroupViewV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/📣️publication/🟦️.ts";
const view=await fleetGroupViewV1(process.cwd(),process.env).catch(error=>String(error));
console.log(JSON.stringify({cache:readRemoteCachePolicyV1(),execution:readRemoteExecutionPolicyV1(),view},null,1));
