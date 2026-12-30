/** ✉️ `repo fleet agents …` from the shared source, for the time in which the installed `repo` does not know the verb. Usage: bun fleet-agents.ts <arguments after "fleet agents"> */
import {runFleetAgentsCliV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📮️agent-mesh/⌨️command/🟦️.ts";
process.exitCode=await runFleetAgentsCliV1(process.cwd(),process.argv.slice(2),process.env);
