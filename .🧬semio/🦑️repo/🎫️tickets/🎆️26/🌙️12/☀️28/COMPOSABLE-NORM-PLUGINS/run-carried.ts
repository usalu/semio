import { pathToFileURL } from "node:url";
import { join } from "node:path";

const root = process.cwd();
const command = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/⌨️command/🟦️.ts";
const { runFleetRunCliV1 } = await import(pathToFileURL(join(root, command)).href);
process.exitCode = await runFleetRunCliV1(root, ["run", ...process.argv.slice(2)], process.env, console.log);
