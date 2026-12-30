/** 🧪️ Runs the twin projection for VDI 3805 on a scratch copy: `<scratch root> <check|generate> [flags]`. */
import { join } from "node:path";
const { runTwins, renderTwinReport } = await import(join(process.cwd(), "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🧬️schema/🧬️twin-projection/🟦️.ts"));
const [root, command, ...rest] = process.argv.slice(2);
console.log(renderTwinReport(command!, runTwins(root!, [command!, "--under", "✏️s/🔌️plugins/📕️norm", ...rest])));
