/** ✂️ Which declared tests of a stage a landing drops because of `gates.maximumTests`, in the order of the gate. Usage: bun dropped-tests.ts <overlay that holds the stage> <stage> */
import {join} from "node:path";
const root=process.cwd(),[overlay,stage]=process.argv.slice(2),base=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land");
const land=await import(base+"/🟦️.ts"),{landDeclaredTestsV1}=await import(base+"/🔬️gates/🟦️.ts"),policy=await Bun.file(base+"/🔣️.json").json(),changeset=land.landChangesetV1(stage!);
const all=landDeclaredTestsV1(overlay!,changeset) as readonly string[],maximum=policy.gates.maximumTests as number;
console.log(JSON.stringify({declared:all.length,maximum,ran:all.slice(0,maximum),dropped:all.slice(maximum)},null,1));process.exit(0);
