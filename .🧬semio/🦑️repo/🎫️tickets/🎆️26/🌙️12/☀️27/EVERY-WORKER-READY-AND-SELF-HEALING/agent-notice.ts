/** 📮️ Calls `repo fleet agents …` of the live tools, because the installed `repo` does not know the verb yet. Start it with `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0`. Usage: agent-notice.ts send --to=<origin> --notice=<16 hex> --en=<text> --de=<text> | status <id> | list, with --language=en|de. */
import {runFleetAgentsCliV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📮️agent-mesh/⌨️command/🟦️.ts";
process.exit(await runFleetAgentsCliV1(process.cwd(),process.argv.slice(2),process.env));
