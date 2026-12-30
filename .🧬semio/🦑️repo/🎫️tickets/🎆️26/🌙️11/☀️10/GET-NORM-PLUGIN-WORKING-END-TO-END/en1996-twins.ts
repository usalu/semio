/** 🧬️ Runs the schema twin generator on EN 1996 alone: `TWINS_MODE=check|generate`. */
import { runTwins } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🧬️schema/🧬️twin-projection/🟦️.ts";
const report = runTwins(process.cwd(), [process.env.TWINS_MODE ?? "check", "--under", "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪨️en1996"]);
console.log(JSON.stringify(report, null, 1).slice(0, 4000));
