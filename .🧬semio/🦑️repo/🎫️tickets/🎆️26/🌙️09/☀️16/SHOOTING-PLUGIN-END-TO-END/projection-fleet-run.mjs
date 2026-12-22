/** 🛰️ Exercises the current signed fleet command when the installed launcher still holds the previous implementation. */
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { runFleetRunCliV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/⌨️command/🟦️.ts";

const scratch = join(import.meta.dir, "🗑️generated", "fleet-requests");
mkdirSync(scratch, { recursive: true });
process.exitCode = await runFleetRunCliV1(process.cwd(), process.argv.slice(2), process.env, console.log, { scratch });
