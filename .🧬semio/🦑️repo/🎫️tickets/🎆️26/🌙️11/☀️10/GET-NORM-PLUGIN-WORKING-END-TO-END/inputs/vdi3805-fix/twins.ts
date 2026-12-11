import { runTwins, renderTwinReport } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🧬️schema/🧬️twin-projection/🟦️.ts";
const report = runTwins("/Users/ueli/Documents/semio", process.argv.slice(2));
console.log(renderTwinReport(process.argv[2]!, report));
