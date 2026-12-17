import {hostCapacityInheritanceV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1} from "../🎛️control/🟦️.ts";

/** 🧲️ The capacity variables a build process hands to a nested repo command (`repo cargo`, a script, a tool) so that it borrows from the grant its parent holds under the build policy instead of asking the machine for a grant of its own.
 * @see hostCapacityInheritanceV1 */
export const inheritedBuildCapacityEnvironmentV1=(environment:Readonly<Record<string,string|undefined>>=process.env):Readonly<Record<string,string|undefined>>=>hostCapacityInheritanceV1(environment,BUILD_HOST_CAPACITY_POLICY_V1);
