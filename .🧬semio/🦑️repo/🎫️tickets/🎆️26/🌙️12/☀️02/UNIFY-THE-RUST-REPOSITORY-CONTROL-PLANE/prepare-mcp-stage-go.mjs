/** 🐹 Export the authored MCP Go overlay for focused platform qualification. */
import {join} from "node:path";
import {pathToFileURL} from "node:url";
const [output, root, moduleRoot] = process.argv.slice(2);
const planFile = join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🐹️go-plan/🟦️.ts");
const {canonicalGoPlan} = await import(pathToFileURL(planFile).href);
const plan = canonicalGoPlan(moduleRoot);
await Bun.write(output, JSON.stringify({Replace:plan.replacements}));
await Bun.write(output.replace(".json","-build.json"), JSON.stringify({Replace:plan.sourceReplacements}));
console.log(JSON.stringify({sources:Object.keys(plan.sourceReplacements).length,tests:Object.keys(plan.testReplacements).length}));
