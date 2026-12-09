import { runTwins, renderTwinReport, parseTwinArguments } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🧬️schema/🧬️twin-projection/🟦️.ts";
const root = process.cwd();
const argv = process.argv.slice(2);
const started = Date.now();
const report = runTwins(root, argv);
process.stdout.write(renderTwinReport(parseTwinArguments(root, argv).command, report));
console.error(`ms=${Date.now() - started}`);
