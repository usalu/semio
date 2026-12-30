/** 🚉️ The type check the land gate and `repo stage typecheck` call (`landTypecheckV1`, without the importer search) as the switch stage holds it: which compiler starts and how many megabytes it books. Usage: bun typecheck-native-gate.ts <mirror of the stage> (run from the repository root). */
import {join} from "node:path";

const root=process.cwd(),mirror=process.argv[2]!,library="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const gates=await import(join(mirror,library,"🏗️build/🚉️land/🔬️gates/🟦️.ts")),compiler=await import(join(mirror,library,"🏗️build/🔬️typecheck/🟦️.ts")),capacity=await import(join(mirror,library,"🏗️build/🔬️typecheck/🛂️capacity/🟦️.ts"));
const file=library+"/🏗️build/⚙️operations/🗜️runtime/🟦️.ts";
console.log("compiler",compiler.typecheckProgramV1(root));
console.log("classes",capacity.typecheckLineageV1(true),capacity.typecheckLineageV1(false));
const outcome=await gates.landTypecheckLiveV1({root,files:[file],language:"en"});
console.log("passed",outcome.passed,outcome.lines.join("\n"));
process.exit(outcome.passed?0:1);
